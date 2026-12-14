# Game 5062 (U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05062). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901504 top-level bytes in 71 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 28 of 28 named (0 author symbols), 28 of 28 described (6 by rule, 8 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 134 of 134 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 225731 bytes, 18 functions |
| Independent decoder cross-check (Ghidra against capstone) | 904 of 953 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 216035 |
| code | 3446 |
| data | 636287 |
| padding | 18088 |
| unused | 27648 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:Super! | 2 | 83 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:load | 1 | 58 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 74 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:A.PRG (raw code file, load address unknown) | 1 | 657 | 17 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:SINE.TAB (raw code file, load address unknown) | 1 | 0 | 0 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:B.PRG (raw code file, load address unknown) | 1 | 71 | 1 |

## Cases handled

- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:POW_BAR.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:CHR5.HUF: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:MISSION.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:SEL_BITS.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:CHR3.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:SINE.TAB: high-entropy data file (7.88 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:SHIN_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:GAMEOVER.SPR: high-entropy data file (7.91 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:PLANEBOB.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:BADDY_3.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:BACK8_5.SPR: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:MINI_PRO.SPR: high-entropy data file (7.83 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:STATUS.SPR: high-entropy data file (7.89 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:A_SPRITE.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:MAP9.HUF: high-entropy data file (7.64 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:UNLOGO.SPR: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:BADDY_10.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:CHR6.HUF: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:BADDY_8.SPR: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:MICK_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:GREG_PRO.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:BACK8.SPR: high-entropy data file (7.73 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:CHR4.HUF: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:BADDY_6.SPR: high-entropy data file (7.61 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:PROFILE2.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:PROFILES.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:BADDY_4.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:SHOP.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:CHR9.HUF: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:CHR7.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- runtime segment an address: 56 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:Super!: ByteKiller 1.3 (xfd) stream found by ancient scan (1672 -> 1748 bytes) but only 1 of 1 sampled windows are in reference RAM: not used
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:A.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:SINE.TAB: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:B.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf: blocks 1730-1737 (bytes 885760-889856) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.17)
- 2 never-loaded region(s), 187895 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 4 packed track region(s), 13824 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:Super!

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:load

- `load_and_jump_to_game`: Disables DMA, allocates an address bytes via AllocMem, opens dos.library and reads df0:a.prg into chip RAM, then closes the file.
- `copy_backwards_block_downward`: Copies a block of memory backwards from high address to low address by loading the destination at chip RAM address an address, computing a source pointer by subtracting 39744 from it, then looping 39744 times to copy one byte per iteration using a pre-incremented-decremented addressing pattern.
- `frag_move_subq_bne_jmp_eori_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code, then exclusive-ors 112 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_move_lea_bsr_btst_bne_bra`: Short code fragment that saves registers on the stack, then copies 135 to a fixed memory address, then loads the address of a fixed memory address into a5, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `initialize_buffers_and_structures`: Clears a large memory area with zeros, fills another area with 65535, calls another routine in a loop, and then populates several fields in a structure using values from a table and a pointer in a6.
- `initialize_sprite_descriptor_buffers`: Clears 100 longwords starting at offset 400 from the structure in a0, then reads bytes from a global pointer table until it encounters the value 254 as an end marker; for each byte it searches a lookup table at a fixed address to find a matching index, and copies seven bytes from a source table with stride 88 into a destination with stride 40, repeating for all matched entries.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:A.PRG (raw code file, load address unknown)

- `frag_bra_ori_jmp`: Short code fragment that jumps to another point in the code, then merges 0 into d7, then jumps to another point in the code.
- `load_disk_data_with_retry`: Attempts up to three times to execute an operation via a function call, returning immediately on success or continuing the retry loop otherwise.
- `seek_disk_track_by_division`: Divides the input value in d0 by 11 (using divu), compares the quotient with a global variable at offset a fixed address, and returns immediately if they match.
- `load_disk_sector_data`: Configures the floppy disk controller registers (disk length, DMA control, ADKCON, sync) and waits for the drive motor via CIAA port A bit 5 before reading a sector into memory.
- `update_scroll_index_wait_fire`: Reads port B, increments or decrements a global word counter based on bits 0 and 1, toggles bit 2 of port B, stores the counter plus offset 14080 into the structure at a6+32, then waits for bit 5 of port A to clear before writing 39920 to a6+36 twice and 2 to a6+156.
- `set_floppy_disk_stepping_rate`: Validates that the input in d6 is at most 165, then drives CIA-B handshake and step pulses to move the floppy head toward a target track stored in a global variable, using delay loops between steps.
- `configure_cia_port_b_output`: Sets bits 3, 6, 5, and 4 while clearing bits 7 and 3 in the CIA-PRB register at a fixed address to establish a specific output line configuration.
- `reset_floppy_controller_state`: Sets bit 1 of CIA-PRB, then polls bit 4 of CIAA-PRA in a loop while pulsing bit 0 of CIA-PRB with delay loops; once the polled bit clears it zeroes two global variables and sets bit 2 of CIA-PRB.
- `parse_string_into_numeric_index`: Counts the length of a null-terminated string pointed to by a0, then iterates over each character converting lowercase letters in the range 97 to 122 by subtracting 32, accumulating a running sum that is masked to 11 bits with an AND of 2047; after the loop it subtracts 72 from the result as a word and adds 6 if the signed result is negative, returning the final value in d0.
- `frag_movem_lea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies 32767 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_bsr_rts_lea_move`: Short code fragment that calls another routine, then returns, then loads the address of a fixed memory address into a0, then calls another routine, then copies 65535 to the memory at a0 (advancing a0), then copies 65534 to the memory at a0 (advancing a0), then returns.
- `build_display_processor_lists`: Calls a helper routine that initializes a buffer pointed to by a0, then writes three blocks of 16 pairs into that buffer.
- `build_display_processor_list_entries`: Writes pairs of move-word and move-high-word instructions into the buffer pointed to by a0, generating three display-move entries from a chip RAM source address with increasing offsets, then seven more entries referencing a second fixed address; each entry pair advances the Y-coordinate word by four.
- `set_agnes_display_mode_registers`: Writes to Amiga custom registers to configure a 32-color non-interlaced display mode, sets window start and stop positions, sets BPL1MOD and BPL2MOD to 120, then enables DMA for bitplane and color fetches.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies an address to the memory at an offset from a6, then copies the memory at an offset from a6 to d2, then returns, then copies an address to a fixed memory address, then copies 49184 to the memory at an offset from a6, then returns.
- `copy_bitplane_data_from_buffer`: Copies word-sized entries from a global source table at a fixed address into a destination starting at a fixed address using nested loops over 200 rows and 3 columns, then contains an interrupt handler that saves registers, acknowledges interrupts via INTREQ, and re-enables DMA.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels][a].adf:B.PRG (raw code file, load address unknown)

- `save_registers_init_chip`: Writes 135 to the CIA PRB register, stores all CPU data and address registers into consecutive global variables starting at offset a fixed address, calls another routine, then polls bit 6 of CIAA PRA in a loop until it clears.
