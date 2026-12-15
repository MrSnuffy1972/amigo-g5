# Game 5128 (Street Racer (1997)(Guildhall)(AGA)[2884]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05128). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4917380 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 19 of 19 named (0 author symbols), 19 of 19 described (4 by rule, 15 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 224 of 224 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 414 of 414 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2103371 |
| code | 1502 |
| data | 2812507 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Street Racer (1997)(Guildhall)(AGA)[2884].adf:bootblock | 1 | 34 | 3 |
| Street Racer (1997)(Guildhall)(AGA)[2884].ipf#adf:bootblock | 1 | 34 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 346 | 13 |

## Cases handled

- Street Racer (1997)(Guildhall)(AGA)[2884]/Street Racer (1997)(Guildhall)(AGA)[2884].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Street Racer (1997)(Guildhall)(AGA)[2884]/Street Racer (1997)(Guildhall)(AGA)[2884].ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Street Racer (1997)(Guildhall)(AGA)[2884]/Street Racer (1997)(Guildhall)(AGA)[2884].ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address (play-lgpc01): 224 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Street Racer (1997)(Guildhall)(AGA)[2884]/Street Racer (1997)(Guildhall)(AGA)[2884].adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Street Racer (1997)(Guildhall)(AGA)[2884]/Street Racer (1997)(Guildhall)(AGA)[2884].ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Street Racer (1997)(Guildhall)(AGA)[2884].adf:bootblock

- `disable_interrupts_copy_chip_memory`: Writes 32767 to both DMACON and INTENA to disable all DMA and interrupts.
- `obfuscate_stack_with_checksum_loop`: Loads a PC-relative address into a4, then loops 415 times decrementing through the stack: each iteration pops a word, XORs it with a running value seeded from constants 22322 and 43690, adds the status register masked to 40991, pushes the result back, and calls another routine.
- `call_cache_clear_u`: Library stub: loads its arguments and the exec library base, calls CacheClearU and returns its result to the caller.

### Street Racer (1997)(Guildhall)(AGA)[2884].ipf#adf:bootblock

- `disable_interrupts_copy_chip_memory_2`: Identical code to R6: writes 32767 to DMACON and INTENA to disable DMA and interrupts, then loops copying words from a PC-relative source to the address a fixed address until the end pointer is reached.
- `obfuscate_stack_with_checksum_loop_2`: Identical code to R1: loads a PC-relative address into a4, then loops 415 times decrementing through the stack, each iteration popping a word, XORing it with a running value seeded from constants 22322 and 43690, adding the status register masked to 40991, pushing the result back, and calling another routine.
- `call_cache_clear_u_2`: Library stub: loads its arguments and the exec library base, calls CacheClearU and returns its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_palette_and_load_playback`: Waits for five vertical blank pulses by polling bit 5 of the custom interrupt request register, then compares two packed color tables byte-by-byte and writes changed entries to the hardware color registers starting at index 32.
- `initialize_playback_state_and_run_frame`: Stores input pointers and parameters into a local structure, configures custom chip registers for interrupts and DMA control, then calls an initialization routine.
- `verify_checksum_and_copy_block`: Reads a 32-bit magic value from offset 4 of the buffer in a1 via the decode routine, compares it to an expected constant, then reads a 16-bit checksum and verifies it against a running hash computed over 960 decoded longwords.
- `decode_masked_nibble_pair`: Reads two 32-bit words from the buffer pointed to by a1, masks each with the XOR of d4 and a constant, then combines them by shifting the second masked value left by one bit and OR-ing it into the first.
- `handle_joystick_direction_input`: Compares d0 against the word at offset 14 of the structure in a6; if equal it calls another routine and returns.
- `frag_bsr_tst_bne_bclr_nop_bset_rts`: Short code fragment that calls another routine, then tests d7, then branches if the last result was not zero, then clears bit 0 of the memory at an offset from a5, then pauses for one no-operation step (3 times in a row), then sets bit 0 of the memory at an offset from a5, then returns.
- `read_cia_trigger_and_advance_pointer`: Compares the word at offset 14 with offset 16 of the structure in a6; if equal it returns.
- `pulse_cia_portb_and_wait_timer`: Reads the word at offset 22 of the structure in a6, adds 3, then computes a bitmask by clearing that bit position from 125.
- `pulse_cia_portb_bit_pattern`: Reads the 16-bit value at offset 22 of the structure in a6, adds 3 to it, then computes a bitmask by clearing that bit position from 253.
- `wait_for_cia_time_countdown`: Clears CIA TOD counter registers (CRB, TODHI, TODMID, TODLOW) by writing zero to each.
- `wait_for_cia_bit_five_clear`: Tests bit 5 of the byte at offset -512 from a4; if set, it loads d7 with an address and enters a loop that decrements d7 while re-testing the same bit.
- `pulse_cia_portb_and_wait_timer_2`: Pulses bit 1 of the hardware register at offset -1024 from a5, then tests bits 2 and 4 of the register at offset -512 from a4 to decide which path to take.
- `frag_movem_lea_movea_bsr_moveq`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a7 into a7, then copies a7 to a2, then calls another routine, then loads 0 into d1.
