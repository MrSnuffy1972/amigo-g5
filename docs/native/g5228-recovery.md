# Game 5228 (Batman - The Caped Crusader (1988)(Ocean)[0050]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05228). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4456319 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 41 of 41 named (0 author symbols), 41 of 41 described (25 by rule, 11 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 280 of 280 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 768 of 768 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1740291 |
| code | 2198 |
| data | 2712806 |
| padding | 1024 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Batman - The Caped Crusader (1988)(Ocean)[0050].adf:bootblock | 1 | 199 | 3 |
| Batman - The Caped Crusader (1988)(Ocean)[0050].ipf#adf:bootblock | 1 | 199 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 208 | 28 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 162 | 7 |

## Cases handled

- Batman - The Caped Crusader (1988)(Ocean)[0050]/Batman - The Caped Crusader (1988)(Ocean)[0050].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Batman - The Caped Crusader (1988)(Ocean)[0050]/Batman - The Caped Crusader (1988)(Ocean)[0050].ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-0.1: AmigaDOS; T1.0-65.1: Unformatted*; T66.0-79.1: Unformatted)
- Batman - The Caped Crusader (1988)(Ocean)[0050]/Batman - The Caped Crusader (1988)(Ocean)[0050].ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 138 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 142 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- Batman - The Caped Crusader (1988)(Ocean)[0050]/Batman - The Caped Crusader (1988)(Ocean)[0050].adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Batman - The Caped Crusader (1988)(Ocean)[0050]/Batman - The Caped Crusader (1988)(Ocean)[0050].ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Batman - The Caped Crusader (1988)(Ocean)[0050].adf:bootblock

- `allocate_chip_memory_setup_interrupt`: Clears two 16-bit custom chip registers at address a fixed address, then repeatedly calls a library function via offset -198 of the library base in a6 requesting 10240 bytes with flags 2 until the returned pointer is at or above 32768 (chip memory).
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `initialize_blitter_dma_channels`: Disables DMA and interrupts by writing to the custom chip registers, then waits for bit 6 of DMACONR to clear.

### Batman - The Caped Crusader (1988)(Ocean)[0050].ipf#adf:bootblock

- `allocate_blitter_dma_setup`: Clears two 16-bit fields at hardware register offset 384, then repeatedly calls a library function via offset -198 of the library base in a6 requesting 10240 bytes until an allocation succeeds.
- `call_library_vector_456_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `initialize_blitter_dma_channels_2`: Disables DMA and interrupts by writing to the custom chip registers, then waits for bit 6 of DMACONR to clear.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_controller_input_commands`: Increments a global frame counter (resetting it at 7), then polls four input descriptor structures for active flags, calling a sprite-parsing subroutine for each active one.
- `frag_moveq_and_add_jmp`: Short code fragment that loads 15 into d0, then masks d0 with the memory at an offset from a2, then adds d0 to d0, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_moveq_and_move_rts`: Short code fragment that loads 15 into d0, then masks d0 with the memory at an offset from a2, then copies d0 to a fixed memory address, then returns.
- `frag_moveq_and_add_andi_or_rts`: Short code fragment that loads 1 into d0, then masks d0 with the memory at an offset from a2, then adds d0 to d0, then masks a fixed memory address with 253, then merges d0 into a fixed memory address, then returns.
- `frag_move_add_jmp`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0, then jumps to another point in the code.
- `frag_move_moveq_and_sub_cmpi_bpl_rts`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 15 into d0, then masks d0 with the memory at an offset from a2, then subtracts d0 from d1, then compares d1 with 113, then branches if the last result was not negative, then copies 113 to d1, then copies d1 to the memory at an offset from a5, then copies d1 to the memory at an offset from a2, then returns.
- `frag_move_moveq_and_add_cmpi_bmi_rts`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 15 into d0, then masks d0 with the memory at an offset from a2, then adds d0 to d1, then compares d1 with 856, then branches if the last result was negative, then copies 856 to d1, then copies d1 to the memory at an offset from a5, then copies d1 to the memory at an offset from a2, then returns.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a5, then returns.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_moveq_and_bra`: Short code fragment that loads 15 into d0, then masks d0 with the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_lsr_lea_cmp_bne_add_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then shifts d0 right by 4, then loads the address of a location in the code into a0, then copies the memory at an offset from a2 to d1, then compares d1 with the memory at a0 (advancing a0), then branches if the last result was not zero, then adds d0 to d0, then copies an indexed entry from a0 to the memory at an offset from a5, then returns.
- `parse_four_sprite_blocks`: Computes an index into a table by reading a byte from a global pointer, shifts it left by 4 to multiply by 16, and adds two other global offsets to form the final address.
- `parse_block_and_emit_sprite`: Reads a 32-bit value from the source pointer in a0 into the structure pointed to by a2, extracts the upper nibble of the byte at offset 2 as a type index, and uses it to look up data from two global tables (one word-offset table relative to a3 for sprite parameters, one longword table at a fixed address for a base value).
- `handle_cia_audio_interrupt`: CIA-A interrupt handler that acknowledges the custom interrupt request, reads CIA-A peripheral data register bit 0 (fire button), and if set, ORs a high-bit flag with a global word into DMACON to stop audio DMA, then checks four separate global variables for value 1 and clears each one while writing 1 to the corresponding audio channel length register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_frame_and_call_subroutines`: Waits in a loop until a global byte at offset 192 is nonzero, then clears it along with another global.
- `update_timers_and_scramble_palette`: XORs three global words with 7, sets the Amiga VBI interrupt request bit, loads five bitplane high-word registers from a global base address, then updates two countdown timers stored in adjacent global bytes with wrap-around logic.
- `frag_moveq_move_jmp`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `copy_blocks_and_decrement_counter`: Copies sixteen longwords from two source tables into two destination tables using a loop, then decrements a byte counter at offset 923 in chip RAM by 2.
