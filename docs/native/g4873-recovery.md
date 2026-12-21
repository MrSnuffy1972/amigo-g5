# Game 4873 (QIX (1989)(Taito)(NTSC)(US)[3043]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04873). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4889893 top-level bytes in 19 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 18 of 18 units identical (bytes and relocations), 60 raw-word lines |
| Functions named and described | pass, 290 of 290 named (0 author symbols), 290 of 290 described (90 by rule, 149 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3432 of 3432 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 21504 bytes, 38 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10901 of 11362 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2072051 |
| code | 93120 |
| data | 1414792 |
| padding | 3306 |
| unused | 1306624 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| QIX (1989)(Taito)(NTSC)(US)[3043].adf:bootblock | 1 | 13 | 1 |
| QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf:bootblock | 1 | 13 | 1 |
| logged disk load from QIX (1989)(Taito)(NTSC)(US)[3043].adf boot-block load | 1 | 1004 | 61 |
| logged disk load from QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf boot-block load | 1 | 1077 | 43 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 434 | 31 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1919 | 34 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4293 | 61 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 279 | 18 |
| QIX (1989)(Taito)(NTSC)(US)[3043].adf bytes 347136-347648 (code never loaded by a reference run) | 1 | 0 | 0 |
| QIX (1989)(Taito)(NTSC)(US)[3043].adf bytes 357376-363008 (code never loaded by a reference run) | 1 | 90 | 1 |
| QIX (1989)(Taito)(NTSC)(US)[3043].adf bytes 365056-369152 (code never loaded by a reference run) | 1 | 957 | 17 |
| QIX (1989)(Taito)(NTSC)(US)[3043].adf bytes 378368-378880 (code never loaded by a reference run) | 1 | 116 | 1 |
| QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf bytes 347136-347648 (code never loaded by a reference run) | 1 | 0 | 0 |
| QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf bytes 357376-363008 (code never loaded by a reference run) | 1 | 90 | 1 |
| QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf bytes 365056-369152 (code never loaded by a reference run) | 1 | 957 | 17 |
| QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf bytes 378368-378880 (code never loaded by a reference run) | 1 | 116 | 1 |

## Cases handled

- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: file qix_titl.bit (header 31999 bytes, blocks hold 6344): its blocks are judged as raw blocks outside the filesystem
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: file qix (header 121164 bytes, blocks hold 488): its blocks are judged as raw blocks outside the filesystem
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: file atg1.bit (header 31999 bytes, blocks hold 488): its blocks are judged as raw blocks outside the filesystem
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: file atg_over (header 12641 bytes, blocks hold 5368): its blocks are judged as raw blocks outside the filesystem
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1: Unformatted*; T1.0-79.1: AmigaDOS)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: file qix_titl.bit (header 31999 bytes, blocks hold 6344): its blocks are judged as raw blocks outside the filesystem
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: file qix (header 121164 bytes, blocks hold 488): its blocks are judged as raw blocks outside the filesystem
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: file atg1.bit (header 31999 bytes, blocks hold 488): its blocks are judged as raw blocks outside the filesystem
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: file atg_over (header 12641 bytes, blocks hold 5368): its blocks are judged as raw blocks outside the filesystem
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: the boot block reads 8192 bytes from disk offset 11264 to an address (found statically); recovered as a unit
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: the boot block reads 8192 bytes from disk offset 11264 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 384 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1108 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 815 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 244 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 428 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: bytes 347136-347648 look like code no run loaded: recovered position-independently (load address unknown)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: bytes 357376-363008 look like code no run loaded: recovered position-independently (load address unknown)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: bytes 365056-369152 look like code no run loaded: recovered position-independently (load address unknown)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: bytes 378368-378880 look like code no run loaded: recovered position-independently (load address unknown)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: bytes 347136-347648 look like code no run loaded: recovered position-independently (load address unknown)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: bytes 357376-363008 look like code no run loaded: recovered position-independently (load address unknown)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: bytes 365056-369152 look like code no run loaded: recovered position-independently (load address unknown)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: bytes 378368-378880 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-lgpc02) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: 5 logged loads cover 10752 bytes of the image
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: 58 track-loaded blocks found in recovered runtime segments and classified through them
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 11-21 (bytes 5632-11264) hold ASCII text
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 418-424 (bytes 214016-217600) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.54)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 429-455 (bytes 219648-233472) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.69)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 457-460 (bytes 233984-236032) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.11)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 462-491 (bytes 236544-251904) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.00)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 502-502 (bytes 257024-257536) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.66)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 504-567 (bytes 258048-290816) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.77)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 570-570 (bytes 291840-292352) outside the filesystem hold data, not code (opcode density 0.016, entropy 4.54)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 572-675 (bytes 292864-346112) outside the filesystem hold data, not code (opcode density 0.019, entropy 7.10)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 686-686 (bytes 351232-351744) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.29)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 695-696 (bytes 355840-356864) outside the filesystem hold data, not code (opcode density 0.035, entropy 5.79)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 733-733 (bytes 375296-375808) outside the filesystem hold data, not code (opcode density 0.055, entropy 5.70)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 761-813 (bytes 389632-416768) outside the filesystem hold data, not code (opcode density 0.030, entropy 5.85)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 824-824 (bytes 421888-422400) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.66)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 887-887 (bytes 454144-454656) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.76)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 889-889 (bytes 455168-455680) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.82)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 891-901 (bytes 456192-461824) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.41)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].adf: blocks 904-904 (bytes 462848-463360) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.53)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: 5 logged loads cover 10752 bytes of the image
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: 58 track-loaded blocks found in recovered runtime segments and classified through them
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 11-21 (bytes 5632-11264) hold ASCII text
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 418-424 (bytes 214016-217600) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.54)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 429-455 (bytes 219648-233472) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.69)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 457-460 (bytes 233984-236032) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.11)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 462-491 (bytes 236544-251904) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.00)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 502-502 (bytes 257024-257536) outside the filesystem hold data, not code (opcode density 0.004, entropy 2.66)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 504-567 (bytes 258048-290816) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.77)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 570-570 (bytes 291840-292352) outside the filesystem hold data, not code (opcode density 0.016, entropy 4.54)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 572-675 (bytes 292864-346112) outside the filesystem hold data, not code (opcode density 0.019, entropy 7.10)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 686-686 (bytes 351232-351744) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.29)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 695-696 (bytes 355840-356864) outside the filesystem hold data, not code (opcode density 0.035, entropy 5.79)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 733-733 (bytes 375296-375808) outside the filesystem hold data, not code (opcode density 0.055, entropy 5.70)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 761-813 (bytes 389632-416768) outside the filesystem hold data, not code (opcode density 0.030, entropy 5.85)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 824-824 (bytes 421888-422400) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.66)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 887-887 (bytes 454144-454656) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.76)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 889-889 (bytes 455168-455680) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.82)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 891-901 (bytes 456192-461824) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.41)
- QIX (1989)(Taito)(NTSC)(US)[3043]/QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf: blocks 904-904 (bytes 462848-463360) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.53)
- 4 never-loaded region(s), 12288 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### QIX (1989)(Taito)(NTSC)(US)[3043].adf:bootblock

- `initialize_disk_boot_io_request`: Saves the IORequest pointer from a1 into a2, fills in fields of the request structure (offsets 36, 40, and 44 with constants, and command 2 at offset 28), then calls exec.DoIO. If the error byte at offset 31 is nonzero it falls through to jump to absolute address 65536; otherwise it calls exec.SuperState via the Exec base in a6.

### QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf:bootblock

- `retry_disk_io_until_success`: Identical instruction sequence: saves a1 into a2, writes constants to offsets 40, 36, and 44 of the IORequest, sets command 2 at offset 28, and calls exec.DoIO. On nonzero error byte at offset 31 it jumps to absolute address 65536; on zero error it calls exec.SuperState through the Exec library base.

### logged disk load from QIX (1989)(Taito)(NTSC)(US)[3043].adf boot-block load

- `install_exception_vectors_and_decrypt`: Saves registers d0 and a0-a1 to the stack, installs a PC-relative address as the exception vector at absolute address 36 (bus error) and another routine's address at vector 32 (reset).
- `frag_movea_move_not_swap_eor_movem_rte`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a1, then copies the memory at a0 to the memory at an offset from a1, then copies the memory at an offset from a0 to d0, then inverts d0, then swaps the halves of d0, then exclusive-ors d0 into the memory at a0, then restores saved registers from the stack, then returns from the exception.
- `initialize_display_and_decode_graphics`: Disables DMA and interrupts, configures Amiga display registers for a 32-color lo-res mode with copper list and sprite pointers, loads chip memory via disk sector reads, applies a bit-plane decode loop using rotating masks across four interleaved buffers, then switches to a second display mode by writing new BPLCON0 and window dimensions.
- `frag_btst_bne_rte`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns from the exception.
- `frag_movem_move_bmi_bra`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then branches if the last result was negative, then copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `fill_copper_list_display_entries`: Writes four pairs of words (value from a global long plus offsets) into a copper list at a fixed address, advancing the source address by 80 then 32128 bytes between each pair.
- `frag_btst_bne_rte_2`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns from the exception.
- `cycle_color_palette_registers`: Decrements a countdown word in a global variable; when it reaches -1, resets it to 5, computes an offset by adding 16 and masking with 127, then copies seven words from a table (offset by the computed value) into the COLOR06 register block starting at chip address a fixed address.
- `fill_copper_list_with_stride`: Writes four pairs of words from a global long (advancing it by 8000 decimal between each pair) into a fixed copper list address at offsets 2, 6, 10, 14, 18, 22, 26, and 30.
- `process_disk_sector_track_data`: Saves registers d1-d3 and a0-a2, then stores parameters from d0, d2, d3, a0, and a1 sequentially into a buffer pointed to by a2 via PC-relative addressing.
- `update_scroll_offset_counters`: Calls another routine, then subtracts the value in d2 from a global word counter and branches if it reaches zero.
- `frag_move_bsr_tst_movem_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then tests d0, then restores saved registers from the stack, then returns.
- `fill_buffer_with_alternating_pattern`: Fills a buffer of 416 longwords with an alternating one-and-zero bit pattern, unless its first longword already holds that pattern.
- `initialize_sentinel_table_entries`: Loops 11 times using d3 as the counter.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 0 into d1, then returns.
- `wait_for_value_match`: Runs three routines a count number of times, then polls up to ten times for a value equal to 28 and returns when it is found or the attempts run out.
- `blit_mfm_decode_pass`: Programs the blitter with source, mask and destination pointers plus a size computed from a sector offset, then waits for the blitter to finish running one bit-mask pass over a track buffer.
- `step_eleven_position_counter`: Repeats a routine a count number of times while advancing a position counter that wraps every eleven steps.
- `start_blitter_copy_pass`: Computes three blitter pointer values from its input and an offset, programs the blitter control and size registers, and then calls a routine.
- `verify_data_block_checksums_and_integrity`: Saves registers, loads a base pointer, then loops over blocks of 1088 bytes checking sentinel patterns (AAAA and 5555 hex) and secondary markers (an address hex); for each valid block it computes checksums over sub-regions via helper routines, compares them against stored values, and writes corrected data; returns an error code in d0 if any check fails or zero on success.
- `frag_moveq_bra`: Short code fragment that loads 21 into d0, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 26 into d0, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 22 into d0, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 24 into d0, then jumps to another point in the code.
- `frag_moveq_bra_5`: Short code fragment that loads 23 into d0, then jumps to another point in the code.
- `frag_moveq_bra_6`: Short code fragment that loads 25 into d0, then jumps to another point in the code.
- `test_byte_bit_flags`: Reads a byte from the address in a0, tests bit 0 of the preceding byte (a0 minus 1) and branches if set, then tests bit 6 of the loaded byte and branches if set.
- `frag_bclr_move_rts`: Short code fragment that clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `verify_data_block_checksum`: Allocates a stack frame of sixteen bytes, then if d2 is zero stores two longs from the buffer in a0 onto the stack and loops ten times reading longs from a0, masking each with a fixed address and XOR-accumulating into d6.
- `verify_checksum_from_stream`: Calls a helper routine repeatedly to read long values: stores two longs on the stack, then loops reading longs masked with a fixed address and XORing into d6.
- `frag_moveq_bra_7`: Short code fragment that loads 27 into d0, then jumps to another point in the code.
- `frag_move_andi_lsl_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then shifts d0 left by 1, then merges d1 into d0, then returns.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with an address, then copies the top of the stack to d2, then returns.
- `frag_move_moveq_sub_lsl_lsr_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 to d1, then loads 16 into d3, then subtracts d2 from d3, then shifts d0 left by d3, then shifts d1 right by d2, then merges d1 into d0, then returns.
- `frag_movem_move_lsr_bsr_rts`: Short code fragment that saves registers on the stack, then copies d0 to d3, then shifts d0 right by 1, then calls another routine, then copies d3 to d0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `store_masked_bit_pattern`: Builds a masked bit pattern from the input value by inverting the alternating-bit mask and combining it with the input's high bits, then stores it in a longword.
- `scan_buffer_for_sentinel_patterns`: Scans words starting at the pointer in a0 up to an end address computed from d0, comparing each word against AAAA hex and 5555 hex sentinel values.
- `frag_moveq_lea_bra`: Short code fragment that loads 14 into d0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `search_table_for_matching_entry`: Sets a counter in d0 to fifteen and loads a table address into a1, then loops comparing a word at a0 against a target value in d2.
- `frag_subq_movem_rts`: Short code fragment that subtracts 4 from a0, then restores saved registers from the stack, then returns.
- `frag_moveq_movea_bra`: Short code fragment that loads 255 into d0, then copies d0 to a0, then jumps to another point in the code.
- `frag_tst_beq_subq_addq_move_bsr_rts`: Short code fragment that tests d1, then branches if the last result was zero, then subtracts 2 from a1, then adds 2 to d0, then copies the memory at a1 to the stack, then calls another routine, then copies the top of the stack to the memory at a1, then returns.
- `start_blitter_decode_pass`: Programs the blitter control, size and pointer registers for a decode pass, using a shifted parameter and a computed size, then calls a routine.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a2, then branches if the last result was not zero, then returns.
- `frag_move_clr_rts`: Short code fragment that copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `start_disk_dma_read`: Under a condition from the caller, loads the disk buffer pointer, programs the disk control register for an MFM read, enables disk DMA and starts a read of a fixed length.
- `start_disk_dma_write`: When bit three of a status byte is set, points the disk pointer at a buffer, writes control and DMA words, starts a write of a fixed length and returns the routine's result.
- `wait_for_bit_clear_with_timeout`: Loads an address into d0 as a loop counter, then tests bit 1 of the word at offset 30 from a0.
- `update_structure_values`: Writes the word 2 to offset 156 of the structure in a0, writes the word 16384 to offset 36 of the structure in a0, and returns with d0 set to 0.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `deselect_drive_bit`: Clears one drive-select bit in the drive port register, with the bit chosen from a stored drive index, and keeps the other port bits unchanged.
- `reset_drive_and_wait_port`: Writes 255 to the CIAA_PRA register at a fixed address, clears bit 7, then calls a routine to deselect the drive.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `seek_drive_to_track`: Compares the stored track position with the target track, steps the head once for each track of difference, records the new position and returns 0.
- `poll_fire_button_eighty_five_times`: Polls bit 4 of the CIAA_PRA register up to eighty-five times, calling set_port_direction_bit with a value of negative one on each iteration until the bit is set.
- `clear_memory_at_offset`: Loads a word from a memory location, shifts it left by one, uses it as an offset to clear a word at a location pointed to by a0, and returns.
- `set_port_direction_bit`: Calls a routine for a status byte, clears bit one when the sign argument is non-negative, forces bit zero on, writes the byte to the port register and calls a routine.
- `frag_bsr_move`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then copies 15000 to d0.
- `frag_subq_bne_rts`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `build_drive_select_bits`: Builds a drive-select port value by clearing the bit chosen from the drive index, clears a second bit when the drive's stored flag is set, and returns the value.
- `init_sprite_mask_tables`: Clears a longword array through a0, then initializes sprite attribute entries for 14 rows by writing sentinel values at four offsets per row (two at 65535 and two at 8191) and boundary markers (65532) at four positions.

### logged disk load from QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf boot-block load

- `clear_colors_and_save_registers`: Loops 31 times writing zero through the color registers starting at the custom chip color register base, then stores all data registers d0 through d7 and address registers a1 through a6 into consecutive global memory locations along with a return address, and finally writes the upper 16 bits of d0 to an absolute address before trapping.
- `trap_to_exception_handler`: Stores d0 to absolute address 16, restores registers d0-d7 from a stack frame at offset 8, writes those registers through the pointer in a6, loads the address of another routine into a0 and stores it to absolute address 16, then executes an illegal instruction (opcode 4afc) that triggers a trap to the exception handler installed at vector 16.
- `install_vectors_and_xor_decrypt_stack`: Saves registers d0 and a0-a1, writes a PC-relative address to absolute location 36 and another routine's address to vector 32.
- `update_memory_structure`: Saves registers to the stack, reads data from a table through an address pointer, updates memory locations with new values, and performs bit manipulation operations before returning.
- `poll_ciab_port_and_drain_input`: Waits for bit 4 of the CIAB interrupt control register to be set, then stores 32768 into offset 36 of the structure in a0.
- `frag_movem_rte`: Short code fragment that copies several registers to or from memory (2 times in a row), then returns from the exception.
- `initialize_display_and_decode_graphics_2`: Disables DMA and interrupts, clears all sprite control and position registers, then programs the display (32-color mode, 80-pixel bitplane modulo, copper list pointer) and enables DMA with a custom coprocessor jump.
- `handle_raster_beam_interrupt`: Checks bit 5 of the custom interrupt request register and returns immediately if not set.
- `cycle_color_register_palette`: Checks bit 5 of the custom interrupt request register and returns immediately if not set.
- `write_sprite_positions_to_table`: Loads the address of a local data area into a0, then writes five pairs of 16-bit values from two global variables (offsets 62 and 64) into offsets 2 through 30 of that area.
- `store_and_advance_pointer`: Saves several incoming register values into a global variable, then, when a condition holds, divides a value into quotient and remainder and drives another routine, repeatedly adjusting a counter and a pointer while advancing the pointer by a computed amount and resetting the counter.
- `fill_buffer_with_alternating_pattern_2`: Fills a buffer of 416 longwords with an alternating one-and-zero bit pattern, unless its first longword already holds that pattern.
- `mark_slot_until_range`: Loops up to ten times, and while a counter is zero it reads a byte and returns early when that byte is below eleven.
- `wait_for_value_match_2`: Runs three routines a count number of times, then polls up to ten times for a value equal to 28 and returns when it is found or the attempts run out.
- `blit_mfm_decode_pass_2`: Programs the blitter with source, mask and destination pointers plus a size computed from a sector offset, then waits for the blitter to finish running one bit-mask pass over a track buffer.
- `step_eleven_position_counter_2`: Repeats a routine a count number of times while advancing a position counter that wraps every eleven steps.
- `start_blitter_copy_pass_2`: Computes three blitter pointer values from its input and an offset, programs the blitter control and size registers, and then calls a routine.
- `validate_and_decrypt_level_data`: Loads encrypted level data into a work buffer at offset 1668 of a global table, decrypting it using a multi-byte key derived from d3.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `verify_disk_sector_checksum`: Reads 10 longwords from memory at a0 (or via repeated calls to another routine when d2 is nonzero), XOR-folding the even-bit pattern (mask a fixed address) of each into a running checksum in d6.
- `frag_move_andi_lsl_or_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then shifts d0 left by 1, then merges d1 into d0, then returns.
- `frag_move_lsr_subq_moveq_eor_dbra_andi_2`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with an address, then copies the top of the stack to d2, then returns.
- `frag_move_moveq_sub_lsl_lsr_or_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 to d1, then loads 16 into d3, then subtracts d2 from d3, then shifts d0 left by d3, then shifts d1 right by d2, then merges d1 into d0, then returns.
- `frag_movem_move_lsr_bsr_rts_2`: Short code fragment that saves registers on the stack, then copies d0 to d3, then shifts d0 right by 1, then calls another routine, then copies d3 to d0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `store_masked_bit_pattern_2`: Builds a masked bit pattern from the input value by inverting the alternating-bit mask and combining it with the input's high bits, then stores it in a longword.
- `search_buffer_for_marker_pattern`: Scans forward from a0 through a word-aligned buffer up to an end address computed as a0 plus d0.
- `frag_tst_beq_subq_addq_move_bsr_rts_2`: Short code fragment that tests d1, then branches if the last result was zero, then subtracts 2 from a1, then adds 2 to d0, then copies the memory at a1 to the stack, then calls another routine, then copies the top of the stack to the memory at a1, then returns.
- `start_blitter_decode_pass_2`: Programs the blitter control, size and pointer registers for a decode pass, using a shifted parameter and a computed size, then calls a routine.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 6 of the memory at an offset from a2, then branches if the last result was not zero, then returns.
- `frag_move_clr_rts_2`: Short code fragment that copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `start_disk_dma_read_2`: Under a condition from the caller, loads the disk buffer pointer, programs the disk control register for an MFM read, enables disk DMA and starts a read of a fixed length.
- `start_disk_dma_write_2`: When bit three of a status byte is set, points the disk pointer at a buffer, writes control and DMA words, starts a write of a fixed length and returns the routine's result.
- `frag_move_btst_bne_subq_moveq_rts`: Short code fragment that copies an address to d0, then copies the memory at an offset from a0 to d1, then tests bit 1 of d1, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then copies 16384 to the memory at an offset from a0, then loads 255 into d0, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `deselect_drive_bit_2`: Clears one drive-select bit in the drive port register, with the bit chosen from a stored drive index, and keeps the other port bits unchanged.
- `wait_drive_ready_status`: Writes all ones to a control register, calls two routines, then polls a status bit for a fixed count until it clears.
- `seek_drive_to_track_2`: Compares the stored track position with the target track, steps the head once for each track of difference, records the new position and returns 0.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `set_port_direction_bit_2`: Calls a routine for a status byte, clears bit one when the sign argument is non-negative, forces bit zero on, writes the byte to the port register and calls a routine.
- `frag_bsr_move_2`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then copies 15000 to d0.
- `frag_subq_bne_rts_2`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `build_drive_select_bits_2`: Builds a drive-select port value by clearing the bit chosen from the drive index, clears a second bit when the drive's stored flag is set, and returns the value.
- `init_bitplane_masks_and_clear`: Clears a longword-sized region via post-increment, then initializes four chip bitplane data pointer tables at offset 520 of a global structure: sets copper-move values (65535 and 8191) at fixed offsets for each plane pair, writes color register values (6144 and 12) into a table of 178 entries spaced 40 bytes apart, then calls a blitter routine to fill mask data across the bitplane memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bne`: Short code fragment that branches if the last result was not zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_game_state_from_table`: Clears 256 bytes starting at a global variable, reads a mode index from another global variable to look up a type byte and a four-entry longword table, then copies sprite data into a block starting at offset 307E8.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `load_entity_data_from_table`: Stores 13 into a global variable, masks d0 with 15, shifts it left by 2, and uses the result as an index into a pointer table at offset 322B4 to fetch a data record.
- `update_entity_animation_frames`: Increments a global frame counter and returns early if it reaches 6.
- `copy_sprite_data_to_hardware`: Calls another routine, then copies a word from a source structure indexed by d4 into a destination pointer at offset sixteen of a5 plus d4, advances the source by two bytes, and stores the new source address into a long pointer at offset thirty-two.
- `frag_movea_move_rts`: Short code fragment that copies an indexed entry from a5 to a1, then copies d0 to the memory at a1, then returns.
- `update_clamped_value`: Takes a byte and reduces it to a quarter of a global value when that is smaller.
- `update_entity_animators`: Updates per-entity animation state machines indexed by d6, decrementing frame timers and cycling through direction indices with wraparound at 30 and 4 boundaries.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then copies a0 to an indexed entry from a6, then jumps to another point in the code.
- `frag_subq_beq_movea_bra`: Short code fragment that subtracts 1 from an indexed entry from a6, then branches if the last result was zero, then copies an indexed entry from a6 to a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then jumps to another point in the code.
- `frag_clr_move_bra`: Short code fragment that clears an indexed entry from a6, then copies an indexed entry from a4 to a fixed memory address, then jumps to another point in the code.
- `frag_move_btst_beq_addq_movea_bra`: Short code fragment that copies a0 to d0, then tests bit 0 of d0, then branches if the last result was zero, then adds 1 to a0, then copies the memory at a0 (advancing a0) to a1, then copies an indexed entry from a6 to a2, then copies a0 to the memory at a2 (advancing a2), then copies a2 to an indexed entry from a6, then copies a1 to a0, then jumps to another point in the code.
- `frag_move_btst_beq_addq_movea_bra_2`: Short code fragment that copies a0 to d0, then tests bit 0 of d0, then branches if the last result was zero, then adds 1 to a0, then copies the memory at a0 (advancing a0) to a0, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies an indexed entry from a6 to a1, then copies the memory just below a1 (moving a1 down) to a0, then copies a1 to an indexed entry from a6, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then jumps to another point in the code.
- `unpack_entity_frame_data`: Unpacks four bytes from the data pointed to by a0 into per-entity fields indexed by d6 within the structure at a6: stores the high nibble of the first byte scaled by 4 at offset -60, the low nibble of the second byte scaled by 4 at offset 112, the high nibble of the third byte at offset 104, the low nibble of the fourth byte at offset 108, and the fifth raw byte at offset -64.
- `frag_move_bra_4`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6 (3 times in a row), then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6 (4 times in a row), then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies 255 to an indexed entry from a6, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then jumps to another point in the code.
- `frag_move_bra_11`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then jumps to another point in the code.
- `frag_move_bra_12`: Short code fragment that copies the memory at a0 (advancing a0) to an indexed entry from a6, then jumps to another point in the code.
- `load_entity_animation_entry`: Reads a byte from the buffer pointed to by a0, stores it at offset -4 of the entity structure in a6 indexed by d6, then uses that value doubled as an index into a table reached through a global pointer and a base address.
- `frag_clr_move_bsr_bra`: Short code fragment that clears d0, then copies the memory at a0 (advancing a0) to an indexed entry from a6, then calls another routine, then jumps to another point in the code.
- `clear_piece_state`: Copies one state byte to another, clears a second state byte and sets a third to seven.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_run_main_loop`: Initializes a 256-entry pointer table at offset 4, sets up custom registers DMACON to 33664 and INTENA to 49192, configures CIAA interrupt control register, then enters the main game loop which busy-waits on VHPOSR for beam positions, dispatches per-frame subroutines including input polling, display layer rendering, sprite coordinate filling, and conditional drawing based on global state flags.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `poll_joysticks_and_clear_input`: Returns immediately unless bit 5 of the interrupt request register is set; otherwise saves all registers, clears two global bytes, reads joystick port 0 and port 1 data registers to detect directional edges and fire-button state via CIAA_PRA bits 6 and 7, storing results as bitmask flags in the two globals.
- `update_copper_display_list`: Decrements a countdown in a global variable and returns if it is still non-negative; when it reaches zero, resets it to four and copies six 16-bit words from a table into the Copilot (Copper) instruction buffer at chip address a fixed address using a pre-decrement addressing mode.
- `handle_ciaa_keyboard_interrupt`: Clears the CIA-A interrupt request bit in the custom INTREQ register, then checks the CIAA ICR for a set flag at bit three.
- `frag_move_andi_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with 32767, then copies d0 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `process_player_direction_input`: Checks if player input is active and updates direction state based on joystick bits 0, 1, and 2.
- `advance_trail_position_counters`: Decrements a global word at offset 466 and masks it with 15; if zero, subtracts 2 from a global longword at offset 468.
- `advance_trail_and_check_capture`: Advances two counters with modulo-16 skip logic, probes directions against bitplanes via a helper call, then based on a game-state byte either transitions the state to trigger a level reset (copying playfield data and setting COLOR02 to 1111), XORs a trail segment mask from a lookup table into a bitplane at offset 8000 of the trail buffer, or copies saved playfield coordinates back.
- `test_bitmask_against_playfield_planes`: Masks d0 to four bits, doubles it for a word index into a lookup table of 16-bit masks, then ANDs that mask against 16-bit values at offsets zero, 8000, 16000, and 24000 from the pointer in a0.
- `probe_directions_and_mask_bitplanes`: Loads a bitplane base address and a column index from global variables, clears a counter, then calls a helper routine to probe the current position and four neighbors at offsets of negative forty and positive forty bytes.
- `copy_display_data_blocks`: Computes source and destination pointers by applying fixed offsets and a global base address to a0, then loops eleven times copying six bytes per iteration from each source block to the corresponding destination block.
- `draw_overlay_layers_conditionally`: Calls a drawing routine with coordinates from global variables and a base address, then reads a layer count into d7.
- `apply_bitplane_masks_and_overlays`: Adds a global base to a0 and uses d0 as an index into three separate tables.
- `initialize_display_and_sprite_buffers`: Clears four parallel sprite coordinate record buffers via global pointers (two of 10,000 words zeroed with long writes, two of 8,000 words), then fills boundary sentinel values (65535, 8191, 65532) at fixed offsets across all four buffers and initializes 179 rows of sprite records with Y-coordinate 6144 and X-coordinate 12.
- `fill_sprite_coordinate_records`: Checks whether the vertical beam position in VHPOSR is below 252; if so, it writes pairs of 16-bit values from two global variables into five consecutive eight-byte slots at offsets two through thirty-four of two separate display structures.
- `clear_and_initialize_display_data`: Clears a large block of memory at a global pointer to zero using a longword loop with counter 7999, then writes sentinel values (65535, 8191, 65532) at fixed offsets within the structure, fills 178 entries spaced 40 bytes apart with two words each (6144 and 12), calls another routine to initialize bitplane display buffers, and jumps to a tail routine.
- `initialize_level_display_parameters`: Initializes eight sets of display parameters by writing default values into parallel arrays, then configures global coordinate bounds, bitplane pointers, and screen dimensions.
- `fill_random_access_buffer`: Calls an external routine three times per iteration: once masked to four bits for a color index, once masked to two bits for a low byte, and once more masked to two bits that is compared against the stored value and OR-ed into the high byte if different.
- `write_copper_color_registers`: Uses a global index to look up offsets in two tables, computes source addresses for color data, then calls a raster-wait routine.
- `initialize_bitplane_display_buffers`: OR-combines word data from a source table at a fixed address into three parallel bitplane buffers (offset by 24000 and 32000 bytes) across 26 rows with a stride of 40 bytes per row, then copies fixed-pattern words from a second table at a fixed address into the same three buffers over 30 rows.
- `clear_and_render_bitplane_layers`: If two global flag bytes are both zero, it clears 40-byte records at offsets 34 from three separate base pointers across eight rows.
- `set_blitter_operation_mode`: Stores four into a global variable, then tests another global; if that second global is non-zero it writes three words (zero, fourteen, zero) to consecutive addresses starting at a fixed address, otherwise it writes a different set of three words (fourteen, zero, one) to the same addresses.
- `check_sign_and_compare_word_pair`: Tests a global word for negative sign, decrements another global word by one and branches if still non-negative.
- `copy_interleaved_word_pairs_to_buffer`: Copies eight 16-bit words from a source table indexed by d0 and eight from the same table indexed by d1 into a destination buffer at fixed offsets.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (subx.l) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `blit_bitmasked_chip_memory_planes`: Performs a nested loop over Chip memory: an outer loop iterates 139 times decrementing a global counter, and each iteration runs an inner loop of 190 passes that reads four words from two source addresses spaced 8000 bytes apart, applies a 16-bit mask derived from d0 (starting at c000 and rotated right by two each outer pass) to blend bits from both sources, then writes the blended result to two destination buffers.
- `frag_tst_bpl_move_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not negative, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then copies d2 to a fixed memory address (2 times in a row), then copies d3 to a fixed memory address, then copies 5 to a fixed memory address, then clears a fixed memory address, then returns.
- `display_countdown_and_decrement_lives`: If a lives counter is positive, decrements a frame timer and returns early while it has not expired.
- `dispatch_directional_line_draw`: Reads a direction code from a global variable at address 11590, branches on its value (0 through 4 or greater), computes a bitplane offset by doubling a parameter in d1 and adding a direction-dependent byte offset derived from the direction code, then tail-calls a line-drawing routine with the adjusted offset.
- `format_number_with_leading_zeros`: Converts a 16-bit value in d1 into decimal digits by successive division by 10000, 1000, 100, 10, and 1, calling another routine to output each digit; suppresses leading zeros by tracking whether any nonzero digit has been emitted via a flag in d2.
- `output_four_hex_nibbles`: Extracts four nibbles from a 16-bit value in d1 (bits 15-12, 11-8, 7-4, and 3-0), rotating each into the low nibble position, and calls another routine to output each one sequentially; preserves d2 on the stack across the four calls.
- `draw_line_across_bitplanes`: Decodes a packed coordinate word in d0 into a linear offset, computes pointers into three chip bitplane buffers separated by 40 words (80 bytes), and loops over a number of steps given in d1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_move_rts`: Small routine of 2 instructions that copies 0 to d0, then returns.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies 255 to d0, then returns.
- `generate_pseudo_random_byte`: Shifts a 16-bit global value left by one bit, XORs in feedback bits derived from the shifted-out bits, then XORs the result with the value read from the custom chip's random number register at offset seven.
- `draw_boundary_lines_even_indices`: Loops from index 12 down by 2, reading coordinate pairs from two tables at even-indexed offsets and calling a line rasterization routine for each pair; if a global flag is nonzero, repeats the same loop using a second set of tables at different base addresses.
- `draw_boundary_lines_odd_indices`: Identical structure to R3 but reads coordinate pairs from odd-indexed offsets (base addresses shifted by 2 bytes), looping from index 12 down by 2 through two table sets; calls the same line rasterization routine for each pair.
- `rasterize_line_pairs_from_tables`: Loops an index from 12 down by 2, reading coordinate pairs from three indexed tables and calling a line rasterization routine for each pair, then stores the final index shifted right by 2 into a global byte.
- `swap_two_word_arrays`: Swaps the contents of two 16-bit global variables by exchanging them through d0 and d1, then loops seven times swapping corresponding words between two parallel arrays starting at offsets 3E0C4 and 3E126, advancing both pointers each iteration.
- `swap_multiple_paired_word_arrays`: Performs three sequential swap passes over global data: first it loops seven times swapping words at offset 16 and at offset 0 between three pairs of 20-byte-strided structures, then swaps seven words between two arrays starting at offsets 3E0C4 and 3E126, and finally swaps five words between two arrays starting at offsets 4366C and 43678.
- `rasterize_line_onto_bitmask_grid`: Rasterizes a line segment defined by two endpoints (d0,d1) to (d2,d3) onto a 4-plane bitmask grid pointed to by a2, using a Bresenham-style traversal that steps through cells with row stride 40 bytes and column advance of 2 bytes.
- `check_grid_occupancy_and_trigger`: Tests a bitmask from d6 against a word at offset 8128 of the structure pointed to by a2; if the result is zero and a global index equals 12, sets two global words to 1; otherwise if another global flag is zero, jumps to another routine.
- `rasterize_line_with_bitmask`: Takes two coordinate pairs (x0,y0) and (x1,y1), swaps them so x0 <= x1, stores the endpoints into global variables at a fixed address and a fixed address, then computes a starting offset into a bitmap plane addressed via a2 using a 40-byte row stride with three interleaved bit-planes at offsets 0, 16000, and 24000.
- `cycle_palette_colors`: If a global state byte is negative, writes fixed fallback values to COLOR04, offset 10 in chip memory at base a fixed address, COLOR06, and COLOR07, then clears the state byte.
- `update_boundary_segments_and_check`: Iterates four pairs of coordinate tables (at offsets 3e200/3e280, 3e220/3e2a0, 3e240/3e2c0, 3e260/3e2e0) from index 10 down to 0 in steps of 2, calling a line-drawing routine for each segment pair.
- `toggle_direction_control_byte`: Reads a global word to select an offset (either its value or 4), then loads a byte from one of two adjacent globals at offsets 82 and 83 into a working byte at offset 85 depending on whether another flag is zero.
- `draw_line_in_bitmap`: Computes the absolute delta between two endpoints passed in registers (d0/d1 and d2/d3), determines the traversal direction, then iterates from one endpoint toward the other using a Bresenham-style line algorithm.
- `draw_line_between_points`: Draws a line segment between two coordinate pairs (d0/d1 and d2/d3) on a 320-by-200 planar bitmap using Bresenham's algorithm, selecting the dominant axis via XOR sign comparison and storing the endpoint coordinates in global variables at offsets a fixed address and a fixed address.
- `clear_grid_and_init_state`: Clears a 128-word table starting at a global variable by writing -1 into each entry via a loop, then adjusts several fields of nearby global state variables with small constant offsets.
- `reset_round_state_and_spawn_positions`: Clears a 128-entry word table to -1, then computes eight pairs of spawn coordinates by adding or subtracting fixed offsets from two global position values and stores them into two parallel tables.
- `frag_movea_adda_move_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then adds 32000 to a1, then copies 1999 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `trace_line_across_bitmask_grid`: Iterates over entries starting at index 12, stepping by -2 down to 0, reading two pairs of coordinate values from tables at offsets 0 and 16 for each entry.
- `update_player_trail_segments`: Increments a global frame counter and toggles direction flags on alternate frames, then for each of up to eight trail entities (gated by an active-entity count) calls a segment-drawing routine to render the trail line from stored coordinates into a bitmask grid buffer, followed by a collision-checking routine that tests the newly drawn segment against the grid.
- `resolve_input_direction_priority`: Determines a movement direction by testing bitmask flags in two input registers (d0 and d1) against priority constants, consulting global threshold variables for certain branches, and branching to one of several exit paths that correspond to different directional outcomes.
- `test_directional_grid_collision`: Tests bits 3, 2, and 1 of d1 to select a direction offset adjustment in d6 or d7, then checks whether the adjusted coordinates fall within bounds (0 to 3 or 0 to 4) against two global position values; if in bounds and a global flag is zero, jumps to another routine.
- `check_line_segment_collisions`: Checks four directional line segments against a bitmask grid using rotated masks, setting direction flags and incrementing a collision counter in d4 for each blocked segment, while storing a result code into a global variable at offset 7024.
- `resolve_line_segment_direction`: Computes a grid position by calling helper routines twice and comparing results, then tests four directional masks (up, down, left, right) against a bitmask grid at offsets 0, 8000, 16000, and 24000 bytes from the grid pointer, selecting a pair of direction flags based on which directions are clear.
- `resolve_movement_direction_flags`: Tests individual bits of d0 and d1 against masks 1, 2, 4, 8, and C to select one of several branches, each of which increments a global variable by 1 before returning.
- `resolve_grid_collision_direction`: Reads current position globals, calls a collision-check routine with an adjusted pointer, then branches on the returned bitmask (bits 8, 4, or 2) to adjust a horizontal or vertical coordinate by 2, apply wraparound masking against 15, update a pointer, and increment a global counter.
- `clear_border_tile_rows`: Tests a global word for a negative value; if non-negative it branches away, otherwise it loads two pointers from globals, adds offset 360 to each and adds a third global offset to the second pointer, then loops 16 times zeroing two words at offset 65536 and at offset 0 of each pointer while incrementing both.
- `decrement_timer_advance_phase`: Subtracts a global timer value from another global word; if the result reaches zero, reloads it with 8192, increments a phase counter, and dispatches to different handlers based on whether the phase equals two other global values or matches three or two.
- `initialize_position_globals_from_base`: Reads a long from a global address, adds 416 decimal, stores the result into two consecutive long globals, then writes constants 1, 2, 128, 128, 14, and 14 to six word-sized globals before branching to another routine.
- `initialize_position_and_direction_globals`: Reads a global value, adds 416 to it, and stores the result into two globals; sets several other globals to constants 1, 2, 128, 128, 14, and 14; then checks if a counter equals its limit and if so sets bit 15 of that limit.
- `update_bitmask_and_clear_tiles`: Shifts a global counter left by one bit; if nonzero, sets two adjacent global words to 12 and 16, calls another routine with argument 7, sets bit 15 of a third global word, decrements a fourth global word, and returns.
- `update_four_trail_segment_states`: Advances a global frame counter by four each time it reaches 44, resetting it to 28.
- `scan_bitmask_grid_for_occupancy_2`: Loops over a direction table indexed by d1, adjusting pointer a6 by subtracting or adding 40 decimal depending on the direction value (0 through 3), then calls a helper routine to check each position; if the low nibble of d6 reaches 15 or wraps to 0 it returns, otherwise it continues scanning.
- `scan_bitmask_grid_for_occupancy`: Loops 6 times over rows spaced 40 bytes apart in a bitmask grid, ANDing two direction-specific masks (from a lookup table indexed by the low nibble of d0) against words at offsets 0, 2, 8000, 8002, and 24000 from the row pointer; returns 1 in d2 if any match is found, otherwise calls another routine when a global flag is zero.
- `advance_trail_and_trigger_events`: Checks several global flags and countdown bytes, decrementing counters at offsets from a base address; when conditions are met it advances a pointer through a grid by calling a helper twice, updates a direction word via XOR with 12 decimal, calls another routine with the updated state, and jumps through function pointers to trigger further actions.
- `toggle_bitmask_cells_by_direction`: Calls another routine up to four times based on a direction byte in d3, adjusting a direction counter; then reads a mask word from a table indexed by the low nibble of that counter and XORs it with words at offsets 0 and 4000 of a pointer returned by the last call, writing back the results.
- `frag_tst_beq_jsr_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies 1 to a fixed memory address (2 times in a row), then returns.
- `update_score_display`: Clears a set of display rows using repeated blit calls with data from lookup tables, then reads a score value from a global table indexed by a counter, computes the difference from a previous value multiplied by 1000, and updates a running total stored back into that table.
- `run_countdown_and_check_input`: Loads parameters into registers and calls three subroutines, then decrements a global word counter each iteration until it goes negative.
- `advance_state_and_write_copper`: Clears a global byte to 0, then checks a global word; if zero it increments a state counter and compares it to 2.
- `init_level_and_check_input`: When a global state variable equals 4, calls another routine twice, sets a control byte to 4, then loads three groups of bytes from tables into a hardware register via repeated calls (13 iterations with one source address, 2 iterations with a second, and 11 iterations with a third), then resets the control byte to 1.
- `frag_move_or_bne_bra`: Short code fragment that copies 0 to a fixed memory address, then copies a fixed memory address to d0, then merges a fixed memory address into d0 (2 times in a row), then branches if the last result was not zero, then jumps to another point in the code.
- `reset_round_and_check_input`: Sets a global byte to 128 and a global word to 128, then tests that word; if nonzero it branches away.
- `init_copper_display_list`: Clears a large 85-row by 8-entry display list buffer, then writes copper move and wait instructions across four parallel screen regions to produce horizontal line effects.
- `insert_value_into_slot_table`: Calls another routine to obtain a value, masks it to the low 4 bits, and retries if it exceeds 9.
- `update_score_and_trigger_event`: Reads a global index, fetches a 32-bit value from a table at double that index, divides it by 50000, and compares the quotient against a second indexed word array; if the stored value is lower it updates it.
- `frag_clr_movem_rts`: Short code fragment that clears a fixed memory address, then restores saved registers from the stack, then returns.
- `initialize_round_and_run_frame_loop_2`: Calls three sub-routines, increments a global counter, sets a global byte to 4, then runs three loops of 13 iterations each that load bytes from data tables and call an external routine with destination addresses in chip memory.
- `initialize_round_and_run_frame_loop`: Clears multiple global state variables, sets hardware registers including BPLCON0 and COPJMP1, initializes display data by copying sixteen words from a table into chip memory, then calls numerous subroutines to set up boundary segments, trail entities, spawn positions, and player-related tables.
- `iterate_bytes_calling_handler`: Uses d7 as an index shifted left by 2 to look up a data pointer from one table and a byte-stream pointer from another.
- `iterate_bytes_with_delay_calling_handler`: Similar to R2 but passes a constant 40 as an argument to the called handler routine instead of passing the byte value directly.
- `update_dual_entity_positions`: Checks a global frame counter; if nonzero, it clears two entity buffers via a helper call, reads coordinate words from global variables and passes them with offsets to another routine for each of two entities.
- `frag_movea_adda_move_jsr`: Short code fragment that copies a fixed memory address to a0, then adds a fixed memory address to a0, then copies a0 to a fixed memory address, then calls another routine.
- `handle_input_and_initialize_round`: First validates a magic sentinel at a fixed address, returning immediately if it does not match; then reads a global byte and tests a flag, branching through several comparisons against values 80, 81, and 64 to set or clear a global state byte, calling an input-handling subroutine in one path.
- `handle_player_input_and_direction`: On entry, if a global flag is set it clears that flag, plays a sound effect, copies a word array into chip memory at the color register base, sets BPLCON0 to 34816 and loads COP1LCH with a coplist address followed by COPJMP1, then initializes several state variables including a direction byte to 128 and a timer counter to 900.
- `clear_three_word_arrays_to_zero`: Loads a base address from a global variable, then computes three pointers offset by 26804, 28324, and 29844 bytes respectively.
- `fill_word_array_with_ffff`: Reads a global index, fetches a long offset from a table indexed by that value, adds it to a base address from another global variable to form the target pointer.
- `copy_interleaved_word_data_from_source`: Reads a global index to compute a destination pointer via two table lookups and a base address addition.
- `toggle_direction_bit_on_input_change`: Copies a byte from one global variable to another, then masks bit 7 and compares it against a stored previous value.
- `frag_jsr_move_lea`: Short code fragment that calls another routine (2 times in a row), then copies 18 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies 4083 to the memory at an offset from a0, then copies an address to d0, then copies 0 to d2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_table_dispatch_block`: Consists entirely of 29 unconditional branch instructions that form a jump-table dispatch pattern, each branching to a different offset within the surrounding code region.
- `install_trap_handler_vectors`: Saves registers d0 and a0-a1 on the stack, then writes two PC-relative addresses into the exception vectors at absolute addresses 24 and 20.
- `patch_trap_handler_and_validate_string`: Begins with an exception-return sequence that stores a pointer from the stack into a1, copies data through it, XORs a word at offset -4 of the pointed-to block with its bitwise complement swapped into d0, then restores registers and executes rte.
- `frag_sub_bmi_mulu_divu_cmp_blt_moveq_rt`: Short code fragment that subtracts d1 from d0, then branches if the last result was negative, then multiplies d0 by 100 (unsigned), then divides d0 by d1 (unsigned), then compares d0 with 3, then branches if the comparison was less, then loads 0 into d0, then returns.
- `read_input_and_update_table_entry`: Calls helper routines to read input values, checks conditions against a global variable, accumulates a byte value into a pointer target, shifts a word right with carry into bit 15, and XORs the result into a table entry pointed to through a4; falls through to a trap instruction if bounds checking fails.
- `validate_and_transform_data_block`: Calls a routine to obtain a value, looks up a table entry indexed by the saved return address shifted left by one, and calls another routine with that entry.
- `frag_movem_move_moveq_roxl_dbra_rts`: Short code fragment that saves registers on the stack, then copies d0 to d1, then loads 15 into d2, then rotates d1 left through the extend flag by 2, then rotates d0 left through the extend flag by 1, then loops back while counting down d2, then restores saved registers from the stack, then returns.
- `transform_nibbles_with_carry_feedback`: Takes a 32-bit value in d0, swaps to use the upper word, then loops 16 times shifting two bits left per iteration while feeding the carry from one shift into the other via roxl.
- `configure_dma_registers`: Writes several values to the custom hardware registers at offset a fixed address and calls another routine.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (illegal) and then falls through into the code that follows, with no return of its own.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_moveq_bclr_bsr_move_bra`: Short code fragment that loads 255 into d1, then clears bit 7 of d1, then calls another routine, then copies an address to d0, then calls another routine, then jumps to another point in the code.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `clear_cia_pra_joystick_bit`: Writes byte d1 to CIAA PRA at a fixed address, reads a global variable, adds three to it, uses the result as a bit index to clear that bit in d1, and writes the modified value back to CIAA PRA; a second code path tests bit 5 of CIAB PRB and returns zero if set.
- `process_input_and_update_table_entry`: Saves registers d1 through d5, calls a routine and masks the result with 7F hex.
- `clear_word_and_store_zero_on_disk_access`: Saves d1-d4, then tests CIAA_PRA bit 4; if set it shifts d5 right by 3, reads a global variable, doubles it, clears a word at that offset in a table, computes 85 minus the shifted value and stores it as a word into another global location.
- `configure_ciab_prb_bits_and_delay`: Reads two global words for a bit index and a flag, then reads CIAB_PRB, sets bits 0 through 6 via ori, clears the bit at position (first value + 3) using bclr, and if the second global word is nonzero also clears bit 2.
- `push_and_restore_registers`: Pushes two words from registers a3 and a5 onto the stack, decrements d0 by one, rotates d7 right through extended by seven bits, then returns.

### QIX (1989)(Taito)(NTSC)(US)[3043].adf bytes 357376-363008 (code never loaded by a reference run)

- `erase_and_draw_bitmap_cell`: Computes a linear offset from packed row and column fields in d0, then uses it to index into three parallel bitplane buffers (loaded via two global pointers plus a chip-RAM base from a third global).

### QIX (1989)(Taito)(NTSC)(US)[3043].adf bytes 365056-369152 (code never loaded by a reference run)

- `xor_mask_into_grid_cells`: Computes a row index from the pointer in a0 relative to a global table base, derives a column offset with bit 7 set based on alignment, then XORs a value from d0 (ORed with 121) masked by lookup words at four planes of the grid into the cells pointed to by a0.
- `test_bitmask_against_grid_rows`: Clears d1 to zero, then sequentially ANDs the mask in d0 against four 16-bit words read from offsets 0, 8000, 16000, and 24000 of the structure pointed to by a0.
- `test_four_directional_grid_boundaries`: Initializes d7 to zero, then performs four sequential blocks that each call two helper routines with coordinates from a4 and d4; if both helpers return success (d1 equals 1 then 0) it ORs a distinct bit value (1, 4, 2, or 8) into d7, accumulating boundary flags before returning.
- `frag_movea_move_bsr_cmp_bne_tst_rts`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `frag_movea_move_bsr_cmp_bne_tst_rts_2`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `frag_movea_move_bsr_cmp_bne_tst_rts_3`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `frag_movea_move_bsr_cmp_bne_tst_rts_4`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `frag_movea_move_bsr_cmp_bne_tst_rts_5`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `frag_movea_move_bsr_cmp_bne_tst_rts_6`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `frag_movea_move_bsr_cmp_bne_tst_rts_7`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `test_single_directional_grid_boundary`: Copies a4 to a0 and d4 to d0, calls a helper routine; if it returns 1 in d1 then calls another helper, and sets d1 to 1 if that second call also returns 0, otherwise sets d1 to 0 before returning.
- `frag_ror_bcc_addq_bra`: Short code fragment that rotates d0 right by 1, then branches if the carry flag is clear, then adds 2 to a0, then jumps to another point in the code.
- `frag_rol_bcc_subq_bra`: Short code fragment that rotates d0 left by 1, then branches if the carry flag is clear, then subtracts 2 from a0, then jumps to another point in the code.
- `frag_suba_bra`: Short code fragment that subtracts 40 from a0, then jumps to another point in the code.
- `dispatch_coordinate_adjustment_cases`: A jump-table dispatcher that adds 40 decimal to a0 and branches to another routine, or adjusts a4 by subtracting or adding 40 decimal while calling a collision-check subroutine.
- `check_boundary_point_collisions`: Compares coordinate pairs in a5/d5 and a6/d6 against a reference point in a4/d4, returning one if the first pair matches or zero if the second pair matches.
- `scan_rectangular_region_for_collisions`: Takes coordinate bounds in d0-d3, computes a starting address into a grid table via row stride of 40 bytes and column offset from a lookup table at a fixed address, then loops over rows and columns ANDing a bitmask word against data at offset 24000 from each cell pointer.

### QIX (1989)(Taito)(NTSC)(US)[3043].adf bytes 378368-378880 (code never loaded by a reference run)

- `check_adjacent_cells_for_boundary_hits`: Tests bitmask words from d2 or d5 against four word-sized planes (offsets 0, 8000, 16000, 24000) of grid cells at the pointer in a1 and its neighbors.

### QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf bytes 357376-363008 (code never loaded by a reference run)

- `erase_and_draw_bitmap_cell_2`: Computes a linear offset from packed row and column fields in d0, then resolves three chip-memory pointers (a0, a1, a2) to the same cell across different bitplane depths.

### QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf bytes 365056-369152 (code never loaded by a reference run)

- `xor_mask_grid_cells`: XORs the value in d0 (masked with 121) into four word-sized cells at offsets 0, 8000, 16000, and 24000 from a pointer in a0, using lookup masks indexed by the cell position modulo 40.
- `test_bitmask_and_dispatch_boundaries`: Clears d1 to zero, then sequentially ANDs the 16-bit mask in d0 against four words read from offsets 0, 8000, 16000, and 24000 of the structure pointed to by a0, accumulating bits 1, 2, 4, and 8 into d1 for each nonzero match before returning.
- `test_four_directional_grid_boundaries_2`: Initializes d7 to zero, then performs four sequential blocks that each call two helper routines with coordinates from a4 and d4; if both helpers return success (d1 equals 1 then 0) it ORs a distinct bit value (1, 4, 2, or 8) into d7, accumulating boundary flags before returning.
- `frag_movea_move_bsr_cmp_bne_tst_rts_8`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `frag_movea_move_bsr_cmp_bne_tst_rts_9`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `frag_movea_move_bsr_cmp_bne_tst_rts_10`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `frag_movea_move_bsr_cmp_bne_tst_rts_11`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `frag_movea_move_bsr_cmp_bne_tst_rts_12`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `frag_movea_move_bsr_cmp_bne_tst_rts_13`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `frag_movea_move_bsr_cmp_bne_tst_rts_14`: Short code fragment that copies a4 to a0, then copies d4 to d0, then calls another routine, then compares d1 with 1, then branches if the last result was not zero, then calls another routine, then tests d1, then branches if the last result was not zero, then copies 1 to d1, then returns.
- `test_single_directional_grid_boundary_2`: Copies a4 to a0 and d4 to d0, calls a helper routine; if it returns 1 in d1 then calls another helper, and sets d1 to 1 if that second call also returns 0, otherwise sets d1 to 0 before returning.
- `frag_ror_bcc_addq_bra_2`: Short code fragment that rotates d0 right by 1, then branches if the carry flag is clear, then adds 2 to a0, then jumps to another point in the code.
- `frag_rol_bcc_subq_bra_2`: Short code fragment that rotates d0 left by 1, then branches if the carry flag is clear, then subtracts 2 from a0, then jumps to another point in the code.
- `frag_suba_bra_2`: Short code fragment that subtracts 40 from a0, then jumps to another point in the code.
- `adjust_grid_pointer_and_test_bitmask`: Adds 40 decimal to a0 and tail-calls the bitmask test routine.
- `check_boundary_point_collisions_2`: Compares coordinate pairs in a5/d5 and a6/d6 against a reference point in a4/d4, returning one if the first pair matches or zero if the second pair matches.
- `scan_rectangular_region_for_collision`: Computes the width and height of a rectangular region from coordinate pairs in d0/d2 and d1/d3, then scans each row of a grid (stride 40 bytes) checking word-sized bitmasks at offset 24000 against a direction lookup table.

### QIX (1989)(Taito)(NTSC)(US)[3043].ipf#adf bytes 378368-378880 (code never loaded by a reference run)

- `check_boundary_adjacency_flags`: Tests bitmask values from d2 and d5 against word entries at offsets 0, 8000, 16000, and 24000 of grid cells pointed to by a1 and a0, incrementing a counter in d4 on collision.
