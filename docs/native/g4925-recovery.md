# Game 4925 (Shadow Warriors (1990-06-26)(Ocean)[1679]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04925). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9243904 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 27 of 27 named (0 author symbols), 27 of 27 described (12 by rule, 11 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 149 of 149 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 330 of 330 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3770493 |
| code | 1236 |
| data | 5461935 |
| unused | 10240 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 1 of 2).adf:bootblock | 1 | 157 | 9 |
| Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 1 of 2).ipf#adf:bootblock | 1 | 157 | 14 |
| Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 2 of 2).adf:bootblock | 1 | 8 | 2 |
| Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 2 of 2).ipf#adf:bootblock | 1 | 8 | 2 |

## Cases handled

- Shadow Warriors (1990-06-26)(Ocean)[1679]/Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Shadow Warriors (1990-06-26)(Ocean)[1679]/Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1: Unformatted*; T1.0-79.1: AmigaDOS)
- Shadow Warriors (1990-06-26)(Ocean)[1679]/Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Shadow Warriors (1990-06-26)(Ocean)[1679]/Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1748 non-empty blocks: matched against track-loaded segments
- Shadow Warriors (1990-06-26)(Ocean)[1679]/Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-0.1: AmigaDOS; T1.0-69.1: Unformatted*; T70.0-79.1: Unformatted)
- Shadow Warriors (1990-06-26)(Ocean)[1679]/Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1748 non-empty blocks: matched against track-loaded segments
- Shadow Warriors (1990-06-26)(Ocean)[1679]/Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 1 of 2).adf: blocks 2-1759 (bytes 1024-901120) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.15)
- Shadow Warriors (1990-06-26)(Ocean)[1679]/Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 1 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.15)
- Shadow Warriors (1990-06-26)(Ocean)[1679]/Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 2 of 2).adf: blocks 2-11 (bytes 1024-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.44)
- Shadow Warriors (1990-06-26)(Ocean)[1679]/Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 2 of 2).adf: blocks 22-1759 (bytes 11264-901120) hold ASCII text
- Shadow Warriors (1990-06-26)(Ocean)[1679]/Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 2 of 2).ipf#adf: blocks 2-11 (bytes 1024-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.44)
- Shadow Warriors (1990-06-26)(Ocean)[1679]/Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 2 of 2).ipf#adf: blocks 22-1759 (bytes 11264-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- `configure_disk_io` (bootblock): Modifies a byte in CIAB_PRB based on a value from a global variable, sets several custom hardware registers including DSKPTH and DSKSYNC, and enters a loop that waits for a specific bit in the interrupt request register to be set, otherwise it repeats the process. Kind: disk hardware/sync check. Pass path: the branch at an address (bra.b an address) after the bsr.b an address call.
- `configure_disk_transfer_and_wait` (bootblock): Modifies a bit in the CIA B Port A register based on a value from a stack offset, configures custom chip registers for a disk operation, and enters a loop that waits for an interrupt bit to clear before returning. Kind: track/sync check. Pass path: the branch at an address (bsr.b an address) which leads to an address.

## Functions


### Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 1 of 2).adf:bootblock

- `frag_bra_lea_movea_move_dbra_jmp`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies a1 to a2, then copies 255 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to the address in a2.
- `manage_system_state`: Performs hardware initialization and interrupt disabling, modifies a byte in a global variable, enters a loop that calls two different routines, and contains a branch to a jump table or calls two other routines depending on a value in a global variable.
- `execute_loop_and_branch`: Calls another routine, increments a byte in a global variable in a loop until it reaches eleven, then increments a word in another global variable and branches to another routine based on a bit test.
- `configure_disk_io`: Modifies a byte in CIAB_PRB based on a value from a global variable, sets several custom hardware registers including DSKPTH and DSKSYNC, and enters a loop that waits for a specific bit in the interrupt request register to be set, otherwise it repeats the process.
- `search_and_copy_data`: Searches for a specific word in a memory range, and if found, calls another routine to process data and then uses a loop to copy the results into a destination table pointed to by a global variable.
- `frag_move_and_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a1 (advancing a1) to d1, then masks d0 with d7, then adds d0 to d0, then masks d1 with d7, then merges d1 into d0, then returns.
- `increment_cia_register`: Reads a byte from an offset of a global variable, clears bit 7, increments the value, and writes it back to the same offset before calling another routine.
- `frag_move_lsr_btst_beq_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then returns.
- `frag_move_andi_ori_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 192, then merges 8 into d0, then copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.

### Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 1 of 2).ipf#adf:bootblock

- `copy_boot_payload_to_ram`: Copies 256 words from the current location in memory to the start of the system RAM using a loop, then jumps to the start of the copied data.
- `setup_hardware_and_loop`: Sets a memory address, disables interrupts, configures custom hardware registers, modifies a byte in a global variable, calls two different routines within a loop, and performs conditional checks on a hardware register.
- `frag_movea_move_cmpi_bne_clr_jmp`: Short code fragment that copies 740 to a5, then copies a5 to a7, then copies a5 to the memory at an offset from a6, then compares the memory at an offset from a6 with 80, then branches if the last result was not zero, then copies 32767 to a fixed memory address, then clears a fixed memory address (3 times in a row), then jumps to another point in the code.
- `frag_bsr_clr_bra`: Short code fragment that calls another routine, then clears the memory at an offset from a6, then calls another routine, then jumps to another point in the code.
- `frag_bsr_addq_cmpi_bne_move_btst_bra`: Short code fragment that calls another routine, then adds 1 to the memory at an offset from a6, then compares the memory at an offset from a6 with 11, then branches if the last result was not zero, then adds 1 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then tests bit 0 of d0, then branches if the last result was not zero, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `configure_disk_transfer_and_wait`: Modifies a bit in the CIA B Port A register based on a value from a stack offset, configures custom chip registers for a disk operation, and enters a loop that waits for an interrupt bit to clear before returning.
- `scan_for_marker`: Compares values in a memory range against a constant and branches if they do not match.
- `frag_lea_bsr_ror_move_cmp_beq_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a1, then calls another routine, then rotates d0 right by 8, then copies the memory at an offset from a6 to d1, then compares d0 with d1, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `fill_memory_with_processed_data`: Sets the color register to magenta, then enters a loop that calls another routine to process data and stores the result into a table pointed to by a global variable before resetting the color register.
- `frag_move_and_add_or_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a1 (advancing a1) to d1, then masks d0 with d7, then adds d0 to d0, then masks d1 with d7, then merges d1 into d0, then returns.
- `update_cia_byte`: Reads a byte from an offset of a global variable, clears bit 7, increments the value, and writes it back to the same offset before calling another routine.
- `frag_move_lsr_btst_beq_rts_2`: Short code fragment that copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then returns.
- `frag_move_andi_ori_rts_2`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 192, then merges 8 into d0, then copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.

### Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 2 of 2).adf:bootblock

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_lea_move_dbra_jmp`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a0, then copies 255 to d0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.

### Shadow Warriors (1990-06-26)(Ocean)[1679](Disk 2 of 2).ipf#adf:bootblock

- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_lea_move_dbra_jmp_2`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a0, then copies 255 to d0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
