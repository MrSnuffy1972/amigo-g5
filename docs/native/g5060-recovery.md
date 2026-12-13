# Game 5060 (U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05060). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901504 top-level bytes in 73 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 28 of 28 named (0 author symbols), 28 of 28 described (8 by rule, 16 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 134 of 134 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 225731 bytes, 18 functions |
| Independent decoder cross-check (Ghidra against capstone) | 904 of 953 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 219147 |
| code | 3446 |
| data | 637479 |
| padding | 18392 |
| unused | 23040 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:Super! | 2 | 83 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:load | 1 | 58 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 74 | 3 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:A.PRG (raw code file, load address unknown) | 1 | 657 | 17 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:SINE.TAB (raw code file, load address unknown) | 1 | 0 | 0 |
| U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:B.PRG (raw code file, load address unknown) | 1 | 71 | 1 |

## Cases handled

- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:POW_BAR.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:CHR5.HUF: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:MISSION.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:SEL_BITS.SPR: high-entropy data file (7.68 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:CHR3.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:SINE.TAB: high-entropy data file (7.88 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:SHIN_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:GAMEOVER.SPR: high-entropy data file (7.91 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:PLANEBOB.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:BADDY_3.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:BACK8_5.SPR: high-entropy data file (7.72 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:MINI_PRO.SPR: high-entropy data file (7.83 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:STATUS.SPR: high-entropy data file (7.89 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:A_SPRITE.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:MAP9.HUF: high-entropy data file (7.64 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:UNLOGO.SPR: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:BADDY_10.SPR: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:CHR6.HUF: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:BADDY_8.SPR: high-entropy data file (7.75 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:MICK_PRO.SPR: high-entropy data file (7.66 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:GREG_PRO.SPR: high-entropy data file (7.67 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:BACK8.SPR: high-entropy data file (7.73 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:CHR4.HUF: high-entropy data file (7.65 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:BADDY_6.SPR: high-entropy data file (7.61 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:PROFILE2.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:PROFILES.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:BADDY_4.SPR: high-entropy data file (7.82 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:SHOP.SPR: high-entropy data file (7.74 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:CHR9.HUF: high-entropy data file (7.71 bits/byte), classified as packed data
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:CHR7.HUF: high-entropy data file (7.75 bits/byte), classified as packed data
- runtime segment an address: 56 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:Super!: ByteKiller 1.3 (xfd) stream found by ancient scan (1672 -> 1748 bytes) but only 1 of 1 sampled windows are in reference RAM: not used
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:A.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:SINE.TAB: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:B.PRG: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels]/U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf: blocks 1730-1737 (bytes 885760-889856) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.17)
- 2 never-loaded region(s), 187895 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 4 packed track region(s), 13824 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:Super!

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:load

- `load_and_launch_prg_file`: Disables DMA and video, allocates a fixed address bytes of chip memory, opens dos.library, reads a file into the allocated buffer, closes the file, enables interrupts, sets supervisor state, copies 1000 bytes from a loader routine to address a fixed address in a loop, then jumps to the loaded code at offset 28 from the allocation.
- `fill_backward_memory_block`: Checks that the source pointer in a0 is not above the destination at address a fixed address; if valid, it copies 100 bytes backward from high to low using a loop that advances both pointers by 40000 and decrements a counter.
- `frag_move_subq_bne_jmp_eori_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code, then exclusive-ors 112 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_move_lea_bsr_btst_bne_bra`: Short code fragment that saves registers on the stack, then copies 135 to a fixed memory address, then loads the address of a fixed memory address into a5, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `initialize_buffers_and_structures`: Clears a large memory area with zeros, fills another area with 65535, calls another routine in a loop, and then populates several fields in a structure using values from a table and a pointer in a6.
- `initialize_sprite_pointer_table`: Clears 100 longwords in a buffer, then loops reading type bytes from a global stream until it finds the value 254; for each matching type it copies seven bytes from a source table into the cleared buffer at stride intervals.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:A.PRG (raw code file, load address unknown)

- `frag_bra_ori_jmp`: Short code fragment that jumps to another point in the code, then merges 0 into d7, then jumps to another point in the code.
- `load_and_validate_disk_data`: Retries up to 3 times calling an external routine; on failure it initializes Amiga hardware registers (DMACON, DSKLEN, CIA), resets global state, loads disk track data via another routine, then compares a loaded string at offset 433 of the structure in a1 character-by-character against a reference string in uppercase, converting lowercase bytes by subtracting 32.
- `seek_disk_track_by_division`: Divides the input value in d0 by 11 (using divu), compares the quotient with a global variable at offset a fixed address, and returns immediately if they match.
- `decompress_disk_track_data`: Configures the floppy disk hardware registers (DMACON, ADKCON, DSKSYNC, DSKLEN) and waits for a disk read interrupt, then scans loaded track data in memory for sync markers.
- `poll_joystick_and_update_counter`: Reads CIAB_PRB to check a fire button, then increments or decrements a global word counter at a fixed address based on the button state and bit 0 of that counter.
- `set_floppy_disk_stepping_rate`: Validates that the input in d6 is at most 165, then drives CIA-B handshake and step pulses to move the floppy head toward a target track stored in a global variable, using delay loops between steps.
- `configure_cia_port_b_output`: Sets bits 3, 6, 5, and 4 while clearing bits 7 and 3 in the CIA-PRB register at a fixed address to establish a specific output line configuration.
- `reset_floppy_controller_state`: Sets bit 1 of CIA-PRB, then polls bit 4 of CIAA-PRA in a loop while pulsing bit 0 of CIA-PRB with delay loops; once the polled bit clears it zeroes two global variables and sets bit 2 of CIA-PRB.
- `hash_null_terminated_string`: Counts the length of a null-terminated string at a0, then computes a running value by multiplying that length by 13 (negated if the XOR with 13 is negative), iterating over each character: lowercase letters in range 97 to 122 are converted to uppercase by subtracting 32, each character value is added to the running total which is masked to 11 bits, repeating until a null terminator is reached.
- `frag_movem_lea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies 32767 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_bsr_rts_lea_move`: Short code fragment that calls another routine, then returns, then loads the address of a fixed memory address into a0, then calls another routine, then copies 65535 to the memory at a0 (advancing a0), then copies 65534 to the memory at a0 (advancing a0), then returns.
- `build_display_processor_lists_2`: Calls a helper routine that initializes a buffer pointed to by a0, then writes three blocks of 16 pairs into that buffer.
- `build_display_processor_lists`: Writes pairs of word values into a buffer pointed to by a0: first three entries with increasing offsets from 224 and addresses spaced 40 apart, then seven entries starting at offset 288 with fixed address a fixed address.
- `set_agnes_display_mode_registers`: Writes to Amiga custom registers to configure a 32-color non-interlaced display mode, sets window start and stop positions, sets BPL1MOD and BPL2MOD to 120, then enables DMA for bitplane and color fetches.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies an address to the memory at an offset from a6, then copies the memory at an offset from a6 to d2, then returns, then copies an address to a fixed memory address, then copies 49184 to the memory at an offset from a6, then returns.
- `copy_bitplane_data_from_buffer`: Copies word-sized entries from a global source table at a fixed address into a destination starting at a fixed address using nested loops over 200 rows and 3 columns, then contains an interrupt handler that saves registers, acknowledges interrupts via INTREQ, and re-enables DMA.

### U.N. Squadron (1990)(U.S. Gold)[cr Genesis - Angels].adf:B.PRG (raw code file, load address unknown)

- `save_registers_init_chip`: Writes 135 to the CIA PRB register, stores all CPU data and address registers into consecutive global variables starting at offset a fixed address, calls another routine, then polls bit 6 of CIAA PRA in a loop until it clears.
