# Game 5070 (U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05070). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901504 top-level bytes in 75 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 34 of 34 named (0 author symbols), 34 of 34 described (7 by rule, 19 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 134 of 134 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 225731 bytes, 18 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1186 of 1235 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 216523 |
| code | 4370 |
| data | 629780 |
| padding | 18575 |
| unused | 32256 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:Super! | 2 | 83 | 3 |
| type | 2 | 156 | 3 |
| BioTech | 1 | 126 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:load | 1 | 58 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 74 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:A.PRG (raw code file, load address unknown) | 1 | 657 | 17 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:SINE.TAB (raw code file, load address unknown) | 1 | 0 | 0 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:B.PRG (raw code file, load address unknown) | 1 | 71 | 1 |

## Cases handled

- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:POW_BAR.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:CHR5.HUF: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:MISSION.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:SEL_BITS.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:CHR3.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:SINE.TAB: high-entropy data file (7.88 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:SHIN_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:GAMEOVER.SPR: high-entropy data file (7.91 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:PLANEBOB.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:BADDY_3.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:BACK8_5.SPR: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:MINI_PRO.SPR: high-entropy data file (7.83 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:STATUS.SPR: high-entropy data file (7.89 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:A_SPRITE.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:MAP9.HUF: high-entropy data file (7.64 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:UNLOGO.SPR: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:BADDY_10.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:CHR6.HUF: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:BADDY_8.SPR: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:MICK_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:GREG_PRO.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:BACK8.SPR: high-entropy data file (7.73 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:CHR4.HUF: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:BADDY_6.SPR: high-entropy data file (7.61 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:PROFILE2.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:PROFILES.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:BADDY_4.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:SHOP.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:CHR9.HUF: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:CHR7.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- runtime segment an address: 56 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:Super!: ByteKiller 1.3 (xfd) stream found by ancient scan (1672 -> 1748 bytes) but only 1 of 1 sampled windows are in reference RAM: not used
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:s/BioTech: Syncro Packer 4.6 (xfd) stream found by ancient scan (7692 -> 134488 bytes) but only 0 of 8 sampled windows are in reference RAM: not used
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:A.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:SINE.TAB: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:B.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:s/BioTech: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 2 never-loaded region(s), 187895 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:Super!

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### type

- `load_and_parse_data_file`: Opens dos.library and intuition.library, parses a command-line argument for a numeric selector (digits minus 47, defaulting to 2), then opens a file of 1005 bytes, reads it into a buffer, and writes 6-byte records from that buffer into an allocated memory block in a loop driven by the parsed selector value.
- `call_indirect_through_pointer`: Calls a routine through a pointer held relative to a register and then returns.
- `frag_movea_move_clr_jsr_rts`: Short code fragment that copies a location in the code to a6, then copies a location in the code to d1, then clears d0, then calls another routine, then returns (2 times in a row).

### BioTech

- `decompress_rle_encoded_data_2`: Decodes RLE-compressed data by reading control bytes from a source buffer pointed to by a0 (traversed backward) and writing decompressed bytes to a destination buffer in a1.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (clr.w) and then falls through into the code that follows, with no return of its own.
- `decompress_rle_encoded_data`: Decodes RLE-compressed data from a source buffer in a0 into a destination buffer in a1.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:load

- `load_and_launch_program_file`: Disables DMA and interrupts, allocates memory of a fixed address bytes via the OS, opens a file from disk using a filename string, reads its contents into the allocated buffer, closes the file handle, then re-enables DMA with bit 15 set.
- `copy_backward_block_loop`: Loads a source pointer at chip memory address an address into a1 and sets d0 to 39,996 as a byte count.
- `frag_move_subq_bne_jmp_eori_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code, then exclusive-ors 112 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_move_lea_bsr_btst_bne_bra`: Short code fragment that saves registers on the stack, then copies 135 to a fixed memory address, then loads the address of a fixed memory address into a5, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `initialize_buffers_and_structures`: Clears a large memory area with zeros, fills another area with 65535, calls another routine in a loop, and then populates several fields in a structure using values from a table and a pointer in a6.
- `clear_buffer_and_load_sprite_patterns`: Clears 100 longwords (400 bytes) below offset 400 from the pointer in a0 using a dbra loop.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:A.PRG (raw code file, load address unknown)

- `frag_bra_ori_jmp`: Short code fragment that jumps to another point in the code, then merges 0 into d7, then jumps to another point in the code.
- `initialize_floppy_and_load_data`: Retries up to three times by calling an external routine at a fixed address until it returns zero.
- `load_disk_sector_data_2`: Divides the input value in d0 by 11 and compares the quotient with a global variable, returning early if they match.
- `load_disk_sector_data`: Initializes the floppy disk controller by writing DMA control, audio, and sync values, waits for the drive motor to spin up via the CIA port bit 5, then reads ten sectors from the disk into a buffer.
- `handle_joystick_direction_change`: Reads a global direction counter and tests bit 1 of the CIAA_PRA register; depending on whether that bit is set or clear, it either decrements or increments the counter (clamped between 0 and 1) after checking its current low bit.
- `step_floppy_to_target_track`: Validates that the input in d6 is at most 165, then drives CIA-B handshake and step pulses to move the floppy head toward a target track stored in a global variable.
- `configure_cia_port_b_output`: Sets bit 3 of CIA-PRB to select the data direction register, clears bit 7, then sets bits 6, 5, and 4 while clearing bit 3 to restore the data register.
- `reset_floppy_controller_state`: Sets bit 1 of CIA-PRB, then polls bit 4 of CIAA-PRA in a loop while pulsing bit 0 of CIA-PRB with delay loops of 8000 iterations.
- `hash_string_to_index`: Counts the length of a null-terminated string at a1, computes an initial value from that length multiplied by 13 with sign adjustment via XOR against 13, then iterates over each character converting lowercase (97-122) to uppercase by subtracting 32 and accumulating into a running total masked to 11 bits.
- `frag_movem_lea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies 32767 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_bsr_rts_lea_move`: Short code fragment that calls another routine, then returns, then loads the address of a fixed memory address into a0, then calls another routine, then copies 65535 to the memory at a0 (advancing a0), then copies 65534 to the memory at a0 (advancing a0), then returns.
- `build_display_list_entries_2`: Calls a helper routine to initialize a buffer pointed to by a0, then writes three blocks of 16 word pairs into that buffer.
- `build_display_list_entries`: Writes display list move and load entries into a buffer pointed to by a0.
- `set_agnes_display_mode_registers`: Writes to Amiga custom registers to configure a 32-color non-interlaced display mode via BPLCON0, sets window horizontal start and stop positions, sets vertical start and stop positions, sets BPL1MOD and BPL2MOD to 120, then briefly enables DMA for bitplane and color fetches before disabling most channels.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies an address to the memory at an offset from a6, then copies the memory at an offset from a6 to d2, then returns, then copies an address to a fixed memory address, then copies 49184 to the memory at an offset from a6, then returns.
- `copy_bitplane_data_from_buffer`: Copies word-sized entries from a global source table at a fixed address into a destination starting at another fixed address using nested loops over 200 rows and 3 columns per row.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][h SR - Biotech].adf:B.PRG (raw code file, load address unknown)

- `save_registers_init_chip`: Writes 135 to the CIA-B PRB register, stores a constant and all CPU data and address registers into consecutive global variables starting at a fixed address, calls another routine, then polls bit 6 of CIA-A PRA in a loop until it clears.
