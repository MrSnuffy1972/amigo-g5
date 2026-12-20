# Game 5075 (U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05075). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901280 top-level bytes in 75 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 46 of 46 named (0 author symbols), 46 of 46 described (12 by rule, 22 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 40 of 40 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 225731 bytes, 18 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1871 of 1920 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 218167 |
| code | 6354 |
| data | 646782 |
| padding | 18201 |
| unused | 11776 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Run | 2 | 435 | 12 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:SUPER! | 1 | 99 | 3 |
| Disk-Validator | 1 | 386 | 1 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:MWB | 2 | 24 | 4 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:unM | 1 | 155 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:load | 1 | 58 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 25 | 1 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:A.PRG (raw code file, load address unknown) | 1 | 657 | 17 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:SINE.TAB (raw code file, load address unknown) | 1 | 0 | 0 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:B.PRG (raw code file, load address unknown) | 1 | 71 | 1 |

## Cases handled

- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:POW_BAR.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:CHR5.HUF: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:MISSION.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:SEL_BITS.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:CHR3.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:SINE.TAB: high-entropy data file (7.88 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:SHIN_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:GAMEOVER.SPR: high-entropy data file (7.91 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:PLANEBOB.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:BADDY_3.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:BACK8_5.SPR: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:MINI_PRO.SPR: high-entropy data file (7.83 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:STATUS.SPR: high-entropy data file (7.89 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:A_SPRITE.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:MAP9.HUF: high-entropy data file (7.64 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:UNLOGO.SPR: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:BADDY_10.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:CHR6.HUF: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:BADDY_8.SPR: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:MICK_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:GREG_PRO.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:BACK8.SPR: high-entropy data file (7.73 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:CHR4.HUF: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:BADDY_6.SPR: high-entropy data file (7.61 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:PROFILE2.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:PROFILES.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:BADDY_4.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:SHOP.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:CHR9.HUF: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:CHR7.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- extended reference run ignored: it does not re-execute 34 of the 45 PCs the canonical run logged (32881 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 2 64 KB pages each with >= 29491 distinct PCs executed, 32768 of its 32881 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- runtime segment an address: 20 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:SUPER!: TetraPack 2.2 (xfd) stream found by ancient scan (3364 -> 131072 bytes) but only 0 of 3 sampled windows are in reference RAM: not used
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:MWB: ShellScript Exe (xfd) stream found by ancient scan (2408 -> 17 bytes) but only 0 of 0 sampled windows are in reference RAM: not used
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:unM: DefJam Cruncher 3.2 (xfd) stream found by ancient scan (3796 -> 12288 bytes) but only 0 of 3 sampled windows are in reference RAM: not used
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:A.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:SINE.TAB: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:B.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf: blocks 1730-1737 (bytes 885760-889856) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.17)
- 2 never-loaded region(s), 187895 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 4 packed track region(s), 13824 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_entity_from_template`: Initializes an entity structure by setting a status bit via the input register, then populates multiple fields (position, velocity, sprite data, flags) from template tables indexed by values stored in the entity.
- `spawn_projectile_from_template_2`: Reads a template index from the entity structure in a1, computes a sprite-table base offset by adding 11 to the value at offset 12 of that structure and stores it at offset 16, then calls a memory allocation routine via a function pointer table with size 4.
- `spawn_projectile_from_template`: Computes a sprite-table base offset by adding 11 to the value at offset 12 of the structure in a1, stores it at offset 16, and sets a loop counter from the value at offset 20 minus one.
- `initialize_projectile_spawn_state`: Writes a type byte of 10 into a sprite table entry indexed by two offsets from the structure in a1, copies velocity fields from a source sprite slot to the new slot, clears additional fields, and calls a memory allocation routine with size 88.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `allocate_entity_and_initialize_fields`: Copies the value at offset 60 of the entity structure in a1 to offset 104, then calls an allocation routine via a5 with parameters including a base address from offset 132 of a2 shifted right by 2, a constant 800, and the value at offset 32 of the entity.
- `free_entity_and_clear_slots_2`: Frees two deallocation routines via function pointers at offsets 88 and 12 of the entity structure in a1, then copies four fields from offsets 88 through 100 of that entity into the destination pointed to by a0.
- `free_entity_and_clear_slots`: Calls two deallocation routines via a function pointer table, copies four fields from offsets 88 through 100 of the entity structure in a1 and calls another routine with them, then stores zero at offset 124 and copies offset 0 to offset 128.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:SUPER!

- `decode_compressed_data_block`: Copies bytes from a source table to a destination buffer in chip RAM, then reads longwords from the stack as control codes: each longword's low byte is written through a pointer to the color register and its remaining bits are shifted out one at a time, calling helper routines when the value reaches zero to fetch more data.
- `pops_word_and_shifts_register`: Pops a longword from the stack pointed to by a0, stores its low byte into d7 and writes that word to the address in a5, then sets the T-bit of the condition code register (CCR to 16) and rotates d0 right through extended by one bit before returning.
- `count_set_bits_in_word`: Loops d1 times, shifting a 32-bit value in d0 right by one each iteration and accumulating the carry into d2 to count the number of set bits.

### Disk-Validator

- `update_hud_and_init_bitmask`: Writes a character digit into a display buffer at an offset derived from a global counter, updates several fields in a global state structure including clearing counters at offsets 764 and 768, then initializes a bitmask table by iterating over entries and computing shift amounts and word indices for each bit position.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:MWB

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `subtract_table_then_open_dos`: Subtracts a fixed value from every byte of a table, then calls the system library routine that opens an old-style library for the dos library name referenced here.
- `frag_movea_clr_move_jsr_rts`: Short code fragment that copies a fixed memory address to a6, then clears d2, then copies a fixed memory address to d3, then calls another routine, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:unM

- `decode_multi_level_compressed_block`: Copies bytes from a source table to a destination buffer, then reads longwords from the stack as control codes.
- `fetch_byte_and_emit_bit`: Pops a longword from the stack pointed to by a0, stores its low byte into d7, and writes that word as a 16-bit value to the address in a5.
- `count_trailing_zero_bits`: Shifts a 32-bit value in d0 right one bit at a time for d1 iterations, calling another routine whenever the shifted value becomes zero to refill it.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:load

- `load_and_launch_prg_file`: Disables DMA and interrupts, allocates an address bytes of chip memory via exec.AllocMem, opens dos.library, reads the file df0:a.prg into that buffer, closes the file, restores the supervisor state, copies 1000 bytes from a local table to address 60000, then jumps to offset 28 of the loaded program's chip memory.
- `copy_chip_block_downward`: Copies a block of 40000 bytes downward in chip memory by comparing the destination at address an address with the source pointer in a0 and, if the destination is not above the source, advancing both pointers by 40000 and copying 1 byte at a time from high to low using a backward-decrementing loop of 40000 iterations.
- `frag_move_subq_bne_jmp_eori_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code, then exclusive-ors 112 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_library_function_six_times`: Calls the library function at offset -222 of the open library at 5120 six times: first with d1 equal to zero, then with d1 set to each of four consecutive addresses spaced 16 bytes apart starting at decimal an address, and finally once more with d1 equal to zero.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:A.PRG (raw code file, load address unknown)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `loads_disk_data_with_retry`: Calls another routine up to four times, retrying on failure, then initializes chip-set registers at the custom base address (disk length, DMA control, interrupt requests), calls a floppy controller reset routine, and copies blocks of 32-byte records from a source structure into a global buffer via repeated movem transfers.
- `seek_disk_track_by_division`: Divides the input value in d0 by 11 (using divu), compares the quotient with a global variable at offset a fixed address, and returns immediately if they match.
- `read_disk_sector_and_decode`: Reads a disk sector by configuring DMA, waiting for the disk motor to spin up via CIAA_PRA bit 5, clearing pending interrupt requests, and calling a sub-routine to perform the actual read.
- `poll_joystick_direction_and_fire`: Reads a direction counter from a global variable and tests bit 1 of CIAA_PRA for a fire-button press.
- `set_floppy_disk_stepping_rate`: Validates that the input in d6 is at most 165, then drives CIA-B handshake and step pulses to move the floppy head toward a target track stored in a global variable, using delay loops between steps.
- `configure_cia_port_b_output`: Sets bits 3, 6, 5, and 4 while clearing bits 7 and 3 in the CIA-PRB register at a fixed address to establish a specific output line configuration.
- `reset_floppy_controller_state`: Sets bit 1 of CIA-PRB, then polls bit 4 of CIAA-PRA in a loop while pulsing bit 0 of CIA-PRB with delay loops; once the polled bit clears it zeroes two global variables and sets bit 2 of CIA-PRB.
- `decode_string_to_numeric_index`: Counts the length of a null-terminated string pointed to by a0, then iterates over each byte: multiplies the accumulated value by 13 with sign handling, converts lowercase letters (decimal 97 to 122) to uppercase by subtracting 32, adds the resulting character code into the running total masked to 11 bits (modulo 2048), repeating until a null byte is reached.
- `frag_movem_lea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies 32767 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_bsr_rts_lea_move`: Short code fragment that calls another routine, then returns, then loads the address of a fixed memory address into a0, then calls another routine, then copies 65535 to the memory at a0 (advancing a0), then copies 65534 to the memory at a0 (advancing a0), then returns.
- `build_display_processor_lists`: Calls a helper routine that initializes a buffer pointed to by a0, then writes three blocks of 16 pairs into that buffer.
- `build_display_processor_lists_2`: Writes display processor list entries into the buffer pointed to by a0: first three four-word blocks with word count 224 and source addresses starting at an address incremented by 40 each iteration, then seven four-word blocks with word count 288 and fixed source address an address, using dbra loops for both passes.
- `set_agnes_display_mode_registers`: Writes to Amiga custom registers to configure a 32-color non-interlaced display mode, sets window start and stop positions, sets BPL1MOD and BPL2MOD to 120, then enables DMA for bitplane and color fetches.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies an address to the memory at an offset from a6, then copies the memory at an offset from a6 to d2, then returns, then copies an address to a fixed memory address, then copies 49184 to the memory at an offset from a6, then returns.
- `copy_bitplane_data_from_buffer`: Copies word-sized entries from a global source table at a fixed address into a destination starting at a fixed address using nested loops over 200 rows and 3 columns, then contains an interrupt handler that saves registers, acknowledges interrupts via INTREQ, and re-enables DMA.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h MWB][t +25 Defjam - Genesis - Angels].adf:B.PRG (raw code file, load address unknown)

- `save_registers_init_chip`: Writes 135 to the CIA PRB register, stores all CPU data and address registers into consecutive global variables starting at offset a fixed address, calls another routine, then polls bit 6 of CIAA PRA in a loop until it clears.
