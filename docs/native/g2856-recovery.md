# Game 2856 (Beavers v1.1 2575): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02856). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (5793863 top-level bytes in 64 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 24 of 24 units identical (bytes and relocations), 251 raw-word lines |
| Functions named and described | pass, 351 of 351 named (0 author symbols), 351 of 351 described (166 by rule, 182 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4929 of 4929 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1448608 bytes, 7 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8343 of 8343 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 141644 |
| code | 29182 |
| data | 5614569 |
| padding | 20 |
| unused | 8448 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 101 | 7 |
| logged disk load from disk.1 | 1 | 0 | 0 |
| logged disk load from disk.1 | 1 | 0 | 0 |
| logged disk load from disk.1 | 1 | 0 | 0 |
| logged disk load from disk.1 | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7837 | 305 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 79 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 32 | 17 |
| logged disk load from disk.1 | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| disk.2:chunks 1902-2276 (bytes 486912-582912)#unpacked (raw code file, load address unknown) | 1 | 35 | 1 |
| disk.2:chunks 2278-2830 (bytes 583168-724736)#unpacked (raw code file, load address unknown) | 1 | 8 | 0 |
| disk.2:chunks 2832-3442 (bytes 724992-881408)#unpacked (raw code file, load address unknown) | 1 | 35 | 1 |
| disk.3:chunks 1302-1490 (bytes 333312-381696)#unpacked (raw code file, load address unknown) | 1 | 8 | 0 |
| disk.3:chunks 1492-1866 (bytes 381952-477952)#unpacked (raw code file, load address unknown) | 1 | 34 | 1 |
| disk.3:chunks 1868-2064 (bytes 478208-528640)#unpacked (raw code file, load address unknown) | 1 | 8 | 0 |
| disk.3:chunks 2066-2454 (bytes 528896-628480)#unpacked (raw code file, load address unknown) | 1 | 33 | 1 |
| disk.3:chunks 2456-2652 (bytes 628736-679168)#unpacked (raw code file, load address unknown) | 1 | 33 | 1 |
| disk.3:chunks 2654-3036 (bytes 679424-777472)#unpacked (raw code file, load address unknown) | 1 | 9 | 0 |
| disk.3:chunks 3038-3228 (bytes 777728-826624)#unpacked (raw code file, load address unknown) | 1 | 34 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |

## Cases handled

- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.1: raw disk image (866304 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2: raw disk image (884736 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: raw disk image (829440 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- Beavers_v1.1_2575/Beavers_v1.1_2575.hdf: hard-disk image (AmigaDOS OFS, 6176 blocks): its filesystem parses and all 7 files in it are byte-identical to the extracted tree Beavers_v1.1_2575_hdf, which is recovered file by file; no block outside the filesystem holds data
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- 4 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 4741 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s0): 73 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.1: 4 executed PCs whose RAM was overwritten before any snapshot match its bytes 560-624: recovered as a unit run at an address
- 12 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 14 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 displacement, 1 immediate+displacement, 1 immediate
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.1: 5 logged loads cover 123904 bytes of the image
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.1: chunks 198-257 (bytes 50688-66048) hold a RNC1: Rob Northen RNC1 Compressor stream (15360 -> 32000 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.1: chunks 544-656 (bytes 139264-168192) hold a RNC1: Rob Northen RNC1 Compressor stream (28928 -> 78198 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.1: chunks 658-1258 (bytes 168448-322304) hold a RNC1: Rob Northen RNC1 Compressor stream (153856 -> 193855 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.1: chunks 1260-1914 (bytes 322560-490240) hold a RNC1: Rob Northen RNC1 Compressor stream (167680 -> 174373 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.1: chunks 1916-2212 (bytes 490496-566528) hold a RNC1: Rob Northen RNC1 Compressor stream (76032 -> 151968 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.1: chunks 2214-3242 (bytes 566784-830208) hold a RNC1: Rob Northen RNC1 Compressor stream (263424 -> 158111 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.1: chunks 3244-3383 (bytes 830464-866304) hold a RNC1: Rob Northen RNC1 Compressor stream (35840 -> 54875 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2: chunks 0-434 (bytes 0-111360) hold 7 packed streams (RNC1: Rob Northen RNC1 Compressor) found by scanning, 98% of the bytes
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2: chunks 436-538 (bytes 111616-137984) hold a RNC1: Rob Northen RNC1 Compressor stream (26368 -> 42448 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2: chunks 540-638 (bytes 138240-163584) hold a RNC1: Rob Northen RNC1 Compressor stream (25344 -> 44176 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2: chunks 640-736 (bytes 163840-188672) hold a RNC1: Rob Northen RNC1 Compressor stream (24832 -> 40080 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2: chunks 738-826 (bytes 188928-211712) hold a RNC1: Rob Northen RNC1 Compressor stream (22784 -> 40834 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2: chunks 828-930 (bytes 211968-238336) hold a RNC1: Rob Northen RNC1 Compressor stream (26368 -> 43944 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2: chunks 932-986 (bytes 238592-252672) hold a RNC1: Rob Northen RNC1 Compressor stream (14080 -> 23162 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2: chunks 988-1246 (bytes 252928-319232) hold a RNC1: Rob Northen RNC1 Compressor stream (66304 -> 26834 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2: chunks 1248-1900 (bytes 319488-486656) hold a RNC1: Rob Northen RNC1 Compressor stream (167168 -> 64000 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2: chunks 1902-2276 (bytes 486912-582912) hold a RNC1: Rob Northen RNC1 Compressor stream (96000 -> 150352 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2:chunks 1902-2276 (bytes 486912-582912)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2: chunks 2278-2830 (bytes 583168-724736) hold a RNC1: Rob Northen RNC1 Compressor stream (141568 -> 142148 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2:chunks 2278-2830 (bytes 583168-724736)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2: chunks 2832-3442 (bytes 724992-881408) hold a RNC1: Rob Northen RNC1 Compressor stream (156416 -> 149830 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.2:chunks 2832-3442 (bytes 724992-881408)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 0-434 (bytes 0-111360) hold 7 packed streams (RNC1: Rob Northen RNC1 Compressor) found by scanning, 98% of the bytes
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 436-538 (bytes 111616-137984) hold a RNC1: Rob Northen RNC1 Compressor stream (26368 -> 42448 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 540-638 (bytes 138240-163584) hold a RNC1: Rob Northen RNC1 Compressor stream (25344 -> 44176 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 640-736 (bytes 163840-188672) hold a RNC1: Rob Northen RNC1 Compressor stream (24832 -> 40080 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 738-826 (bytes 188928-211712) hold a RNC1: Rob Northen RNC1 Compressor stream (22784 -> 40834 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 828-930 (bytes 211968-238336) hold a RNC1: Rob Northen RNC1 Compressor stream (26368 -> 43944 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 932-986 (bytes 238592-252672) hold a RNC1: Rob Northen RNC1 Compressor stream (14080 -> 23162 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 988-1246 (bytes 252928-319232) hold a RNC1: Rob Northen RNC1 Compressor stream (66304 -> 26834 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 1248-1300 (bytes 319488-333056) hold a RNC1: Rob Northen RNC1 Compressor stream (13568 -> 64000 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 1302-1490 (bytes 333312-381696) hold a RNC1: Rob Northen RNC1 Compressor stream (48384 -> 152460 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3:chunks 1302-1490 (bytes 333312-381696)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 1492-1866 (bytes 381952-477952) hold a RNC1: Rob Northen RNC1 Compressor stream (96000 -> 142706 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3:chunks 1492-1866 (bytes 381952-477952)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 1868-2064 (bytes 478208-528640) hold a RNC1: Rob Northen RNC1 Compressor stream (50432 -> 144308 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3:chunks 1868-2064 (bytes 478208-528640)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 2066-2454 (bytes 528896-628480) hold a RNC1: Rob Northen RNC1 Compressor stream (99584 -> 142194 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3:chunks 2066-2454 (bytes 528896-628480)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 2456-2652 (bytes 628736-679168) hold a RNC1: Rob Northen RNC1 Compressor stream (50432 -> 140218 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3:chunks 2456-2652 (bytes 628736-679168)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 2654-3036 (bytes 679424-777472) hold a RNC1: Rob Northen RNC1 Compressor stream (98048 -> 145156 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3:chunks 2654-3036 (bytes 679424-777472)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3: chunks 3038-3228 (bytes 777728-826624) hold a RNC1: Rob Northen RNC1 Compressor stream (48896 -> 139236 bytes)
- Beavers_v1.1_2575/Beavers_v1.1_2575_hdf/Beavers/disk.3:chunks 3038-3228 (bytes 777728-826624)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- RAMSCAN: 3 confirmed routine segment(s) from the run-end RAM image, 108 bytes, added as run-time units
- 10 never-loaded region(s), 1448608 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 2 packed track region(s), 5632 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_video_mode` (runtime segment an address): Sets up video display registers and initializes hardware control bytes, then enters a loop waiting for specific input flags before proceeding with further hardware configuration and data processing. Kind: disk hardware sync/check. Pass path: The routine initializes video mode and performs disk synchronization checks via ADKCON and DSKSYNC registers. On successful completion (no branch taken to error handling), it returns with the value from the last call to u5__sub_524C(), whic.
- `initialize_hardware` (runtime segment an address): Sets up hardware registers including interrupt and DMA control, clears color table entries, configures display registers, and initializes various game state variables before starting the main game loop. Kind: disk hardware check. Pass path: The routine initializes hardware and sets up COP1 (co-processor) jump, then calls u5__sub_7E7A(). If the disk hardware check passes (e.g., correct disk in drive, valid track sync, etc.), execution continues normally. The check likely involv.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `clear_memory_region`: Clears a large memory region by zeroing out each word location, then sets up various jump table entries with function pointers and return addresses.
- `frag_movea_jsr_rts`: Short code fragment that copies a location in the code to a2, then calls another routine, then returns.
- `frag_move_andi_movea_rts`: Short code fragment that copies a1 to d3, then masks d3 with an address, then copies d3 to a1, then copies the memory at a1 (advancing a1) to the memory at an offset from a2, then copies the memory at a1 (advancing a1) to d3, then returns.
- `frag_andi_lea_move_moveq_rts`: Short code fragment that masks d0 with 15, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then loads 255 into d0, then loads the address of a fixed memory address into a0, then returns.
- `process_vertex_data`: Reads vertex coordinates from a memory location, performs arithmetic operations on them, and calls another routine with modified data before returning.
- `frag_move_addq_movea_jsr_rts`: Short code fragment that copies a location in the code to d2, then adds 1 to d2, then copies the status register to the stack, then copies 9984 to the status register, then copies a location in the code to a2, then calls another routine, then copies the top of the stack to the status register, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies an address to the memory at an offset from a0, then returns.
- `adjust_velocity`: Performs conditional arithmetic on a velocity value based on bit tests and a lookup table, with bounds checking.
- `frag_move_tst_beq_bgt_add_blt_moveq_bra`: Short code fragment that copies 4096 to d6, then tests d2, then branches if the last result was zero, then branches if the comparison was greater, then adds d6 to d2, then branches if the comparison was less, then loads 0 into d2, then jumps to another point in the code.
- `frag_sub_bgt_moveq_rts`: Short code fragment that subtracts d6 from d2, then branches if the comparison was greater, then loads 0 into d2, then returns.
- `clamp_velocity`: Adjusts a velocity value by adding or subtracting a fixed amount based on its sign, with boundary checks.
- `update_position_counter`: Decrements a word counter at offset 284 of the structure in a0, resets it to zero if it underflows, and updates position data based on bit tests of register d0.
- `validate_position`: Checks specific bits in a register and performs conditional updates to position data based on comparison results.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_movea_jsr_moveq_btst_beq_move_bra`: Short code fragment that copies the memory at an offset from a6 to a1, then calls the routine whose address is in a1, then loads 0 into d1, then tests bit 1 of d0, then branches if the last result was zero, then copies 16384 to d1, then jumps to another point in the code.
- `frag_btst_beq_move_bmi_bgt_bra`: Short code fragment that tests bit 0 of d0, then branches if the last result was zero, then copies an address to d1, then copies d1 to the memory at an offset from a0, then copies the memory at an offset from a0 to d1, then branches if the last result was negative, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_addi_blt_move_bra`: Short code fragment that adds 2048 to d1, then branches if the comparison was less, then copies 0 to d1, then jumps to another point in the code.
- `clamp_velocity_2`: Clamps a velocity value to a range between negative an address and positive an address, updating a global structure with the clamped result.
- `frag_cmp_bgt_move_add_jsr_rts`: Short code fragment that compares d1 with an address, then branches if the comparison was greater, then copies an address to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then adds d0 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then adds d0 to the memory at an offset from a0, then calls another routine, then returns.
- `frag_move_subq_tst_beq_addi_subi_movea`: Short code fragment that copies the memory at an offset from a0 to d5, then subtracts 7 from d5, then tests the memory at an offset from a0, then branches if the last result was zero, then adds 30 to d5, then copies the memory at an offset from a0 to d6, then subtracts 20 from d6, then copies 17426 to a3, then calls another routine, then returns.
- `frag_move_movea_tst_beq_jsr_rts`: Short code fragment that copies the memory at an offset from a0 to d6, then copies the memory at an offset from a0 to d5, then copies 17088 to a3, then tests the memory at an offset from a0, then branches if the last result was zero, then copies 17184 to a3, then calls another routine, then returns.
- `calculate_collision`: Updates collision detection coordinates by adding velocity components to position values across multiple object entries.
- `process_collision`: Updates collision boundaries by adding velocity components to position values, with conditional checks for equality.
- `frag_lea_bsr_move_subq_bmi_movea_dbra_r`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a1, then copies the memory at an offset from a6 to d7, then subtracts 1 from d7, then branches if the last result was negative, then copies the memory at a1 (advancing a1) to a0, then calls another routine, then loops back while counting down d7, then returns.
- `update_physics`: Calculates new physics coordinates by adding velocity components to position values and updates boundary data.
- `initialize_graphics_structures_2`: Initializes three graphics data structures by setting specific byte values and memory addresses, then repeatedly calls other routines until a condition is met.
- `manage_counter`: Increments or decrements a counter based on conditions, with calls to external routines when boundaries are reached.
- `check_input_condition`: Tests input conditions and triggers an external routine call when specific boundary checks are met.
- `clear_sprite_table`: Clears a sprite table by setting 256 words to zero, but only if certain conditions about a global variable and a status flag are met.
- `process_collision_2`: Evaluates collision between a beaver and terrain elements, calculating position adjustments and updating movement state based on terrain properties.
- `update_beaver_state`: Updates the state of a beaver object based on collision detection with terrain data, modifying position and movement flags.
- `frag_lea_tst_beq_rts_movea_move_sub_jsr`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then returns, then copies the memory at an offset from a0 to a1, then copies the memory at an offset from a0 to d0, then subtracts the memory at an offset from a0 from d0, then calls another routine (2 times in a row), then returns.
- `update_collision_data_3`: Processes collision detection data by comparing values from a table with parameters from a structure, updating position and velocity information for objects.
- `update_collision_data_2`: Processes collision detection data by comparing values from a table with parameters from a structure, updating position and velocity information based on comparison results.
- `decrement_and_check_collision`: Decrements a counter in a global variable and iterates through a table of objects, checking a specific flag in each object's data structure.
- `check_collision_bounds`: Evaluates boundary conditions for collision detection by comparing coordinates and updating position flags, then adjusts object movement based on collision results.
- `handle_collision_response`: Handles collision responses by checking boundary conditions, updating flags and position values, and managing velocity calculations for objects in the game.
- `copy_and_sort_positions`: Copies position data from a source structure to a destination buffer, performs sorting operations on coordinate values, and calculates velocity components for multiple objects.
- `calculate_velocity`: Computes a velocity value based on position differences and stores it in a memory location.
- `check_collision`: Performs collision detection between game objects by comparing coordinates and calling a handler function when collisions are detected.
- `handle_object_collision`: Processes object collisions by checking coordinate boundaries and updating collision flags and positions when overlaps occur.
- `frag_movem_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies 60000 to d0, then copies 3840 to a fixed memory address, then copies 240 to a fixed memory address, then copies 15 to a fixed memory address, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_move_lea_andi_bne_rts`: Short code fragment that saves registers on the stack, then copies 3840 to a fixed memory address, then copies 240 to a fixed memory address, then loads the address of a fixed memory address into a1, then copies the memory at a1 to d0, then masks d0 with 64, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `update_collision_flags`: Updates collision state flags for game objects based on boundary comparisons and clears specific bits in object control words.
- `update_beaver_states`: Processes beaver objects by checking collision conditions with other game entities and updating their state flags and positions based on the results.
- `update_beaver_positions`: Updates horizontal and vertical position deltas for beaver characters based on comparison results with boundary values, then returns.
- `calculate_coordinates`: Compares a value with a threshold, branches if it exceeds the limit, otherwise calls two routines and performs arithmetic operations on coordinate values before storing them in memory.
- `scroll_smooth_position`: Reads a sub-tile offset and direction from the state structure in a6, adjusts a tile coordinate by one when the sub-tile counter reaches 15 or resets it to zero at a boundary, then calls update_position_limit_2 twice to clamp the remaining movement and store the final position.
- `update_position_limit_2`: Adjusts a position value with a calculated limit based on input parameters and calls another routine to handle rendering updates.
- `update_position_limit`: Updates a position value with a calculated limit based on input parameters and calls another routine to handle rendering updates.
- `update_beaver_position`: Adjusts beaver sprite coordinates based on input parameters and updates global position variables.
- `update_sprite_position_4`: Adjusts sprite coordinates by calculating a new position based on input parameters and updates a global variable.
- `adjust_sprite_coordinate`: Adjusts sprite coordinate values by calculating a new position based on input parameters and calls a rendering routine to update display data.
- `render_sprite_tiles`: Processes sprite tile data for rendering by calculating addresses and configuring bit-block transfer operations with custom hardware registers, looping through multiple tile configurations before returning.
- `update_sprite_position`: Adjusts sprite rendering coordinates based on input parameters and updates global display variables.
- `blit_sprite_pattern`: Performs multiple bit-block transfers using pattern data from a table, updating destination pointers and handling vertical synchronization delays between transfers.
- `copy_tile_data`: Copies tile data from a source table to three destination pointers, handling both positive and negative tile indices with different addressing modes, and processes multiple rows and columns of tiles.
- `initialize_graphics_data`: Sets specific memory values at offsets 14, 18, 22, and 26 of a structure pointed to by a6 to fixed constants, then repeatedly calls other routines until a timer reaches zero.
- `copy_max_value`: Compares two long values and copies the larger one from a global variable to another global variable, otherwise it returns immediately.
- `sort_entities`: Processes a list of entities, categorizing them into four groups based on a property value, and updates counters for each group.
- `blit_pattern_data`: Copies pattern data from a source buffer to multiple graphics registers in the custom hardware, performing four blits with incremented addresses and waiting for each blit to complete before proceeding.
- `update_display_registers`: Loads data from multiple memory locations into a2 register, copies word values from those locations to a fixed address, and calls another routine with each value.
- `decrement_timer_and_check_flags`: Decrements a global countdown timer and evaluates multiple flags from a data structure, updating a status flag based on bit tests before branching or calling another routine.
- `update_sprite_position_2`: Calculates and updates sprite coordinates based on input values and boundary checks, modifying position data in memory and handling overflow conditions.
- `update_sprite_data`: Writes sprite coordinates and attributes to memory locations referenced by a5, updates DMA control register status, and performs multiple iterations of coordinate calculations based on input parameters from registers d0, d1, d2, d3, d5, d6, and d7.
- `process_tile_coordinates`: Checks conditions based on structure values and performs calculations to determine tile coordinates, then reads tile data and calls processing routines when the data is non-zero.
- `process_tile_data`: Reads tile data from a memory location, processes it based on a counter, and calls another routine when the data is non-zero.
- `calculate_offset_and_process`: Calculates a memory offset based on parameters from a structure and processes data at that location in a loop, calling another routine when the byte value is non-zero.
- `update_coordinates`: Updates two 16-bit coordinates stored at offsets 180 and 182 of a structure in a6, decrementing them and adding the results to the original values when they are greater than or equal to zero.
- `frag_subq_movea_add_adda_move_bra`: Short code fragment that subtracts 1 from d3, then copies the memory at an offset from a6 to a1, then adds d3 to d3 (2 times in a row), then adds d3 to a1, then copies a1 to a4, then copies the memory at a1 to a1, then copies the memory at a4 to d3, then jumps to another point in the code.
- `check_bit_and_branch`: Subtracts one from a register, uses the result as an index to access memory locations, reads a byte value, tests bit 6 of that byte, and branches based on the test result.
- `check_bit_and_branch_2`: Subtracts one from a register, uses the result as an index to access memory locations, reads a byte value, tests bit 5 of that byte, and branches based on the test result.
- `check_bit_and_branch_3`: Subtracts one from a register, uses the result as an index to access memory locations, reads a byte value, tests bit 4 of that byte, and branches based on the test result.
- `initialize_structure`: Initializes various fields of a structure pointed to by a2 with values from registers and memory locations, including setting bits in a byte at a4, performing arithmetic operations on word values, and copying data between different memory addresses.
- `frag_move_lea_movea_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d3, then loads the address of a fixed memory address into a2, then copies an indexed entry from a2 to a2, then copies d3 to the memory at an offset from a2, then adds 4 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `initialize_object`: Reads data from a global variable, writes it to fields of a structure, and updates counters in global variables.
- `process_game_objects_2`: Iterates through a list of game objects, performs boundary checks on coordinates, calls other routines based on conditions, and updates memory locations with calculated values before returning.
- `update_pointers_and_call_routines`: Updates two pointers based on values from hardware registers, then calls two different routines with those updated pointers as arguments.
- `initialize_memory_blocks`: Writes a 32-bit value of -1 to multiple memory locations in a data structure, then performs bitwise operations on those locations to set specific bits and clear others across multiple iterations.
- `clear_memory_blocks`: Writes zero values to multiple memory locations in a data structure, then performs bitwise AND operations with a fixed address to clear the sign bit of those locations, followed by similar operations on other memory locations.
- `update_graphics_structures`: Initializes multiple graphics data structures with specific byte and word values, updates memory locations with constant values, and repeatedly calls other routines until a condition is met.
- `copy_data_blocks`: Copies data in blocks from four source addresses to a destination address through multiple iterations, processing 10 lines of data per block.
- `initialize_graphics_data_2`: Writes fixed 32-bit values to four word offsets in a structure pointed to by a6, then sets a byte at offset 164 of the same structure to zero, and finally calls several initialization routines.
- `frag_tst_beq_subq_cmpi_bne_addq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then compares a fixed memory address with 450, then branches if the last result was zero, then compares a fixed memory address with 449, then branches if the last result was not zero, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_cmpi_beq_bne_addq_bra`: Short code fragment that compares a fixed memory address with 400, then branches if the last result was zero, then compares a fixed memory address with 399, then branches if the last result was not zero, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_cmpi_beq_bne_addq_bra_2`: Short code fragment that compares a fixed memory address with 350, then branches if the last result was zero, then compares a fixed memory address with 349, then branches if the last result was not zero, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bra`: Short code fragment that copies 20496 to d1, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 20500 to d1, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 20504 to d1, then jumps to another point in the code.
- `frag_moveq_move_bsr_rts`: Short code fragment that loads 0 into d0, then copies 50 to d0, then calls another routine, then returns.
- `update_structure_and_call_routine`: Updates fields in a structure with values from memory locations, then calls another routine with specific parameters, repeating this process four times.
- `update_pixel_pattern`: Updates pixel data patterns based on a global counter value, copying data from multiple source buffers to a destination buffer in a structured loop with specific stride calculations.
- `frag_subq_bne_tst_bmi_move_rts_movea_br`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then tests the memory at a0, then branches if the last result was negative, then copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to d0, then returns, then copies a1 to a0, then jumps to another point in the code.
- `frag_mulu_lea_adda`: Short code fragment that multiplies d0 by 6 (unsigned), then loads the address of a fixed memory address into a0, then adds d0 to a0, then loads the address of a fixed memory address into a1, then adds the memory at a0 (advancing a0) to a1.
- `copy_pixel_data`: Copies pixel data from four source buffers to a destination buffer in a structured pattern, advancing pointers through multiple iterations while maintaining specific offset calculations.
- `transfer_pixel_data`: Transfers pixel data from a large lookup table to a target memory area using indexed addressing and bit manipulation operations, with multiple iterations over a fixed number of elements.
- `bcd_add_bytes`: Performs binary-coded decimal addition on bytes stored at specific memory locations, updating values through a series of decrementing operations and carry propagation.
- `frag_move_jsr_rts`: Short code fragment that copies 1 to the memory at an offset from a6, then calls another routine (6 times in a row), then copies an address to the memory at an offset from a6, then returns.
- `initialize_display_registers`: Clears a global variable at offset 66 of a structure, sets specific bits in another global variable at offset 64, and writes a constant value to a third global variable at offset 68, then calls multiple routines to update display-related data.
- `initialize_blitter_registers`: Sets up blitter control registers and copies structured data from a source table to a destination buffer in chunks, then calls several routines before updating status flags in the structure referenced by a6.
- `set_bits_in_memory`: Sets specific bits in memory locations pointed to by various address registers using bit manipulation instructions with immediate values and logical OR operations.
- `load_pattern_data`: Loads byte values from a lookup table into memory locations using indexed addressing and decrementing loop counters, performing similar operations.
- `calculate_division_result`: Calculates a division result using unsigned division with a divisor of 10, shifts the quotient left by 4 bits, swaps the word order, and performs a bitwise OR operation with the original quotient.
- `frag_move_cmp_beq_bsr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a6, then branches if the last result was zero, then copies 4038 to d1, then copies 2 to d2, then calls another routine, then returns.
- `frag_move_cmp_beq_ble_bsr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a6, then branches if the last result was zero, then copies 4005 to d1, then copies d0 to d2, then compares d2 with 99, then branches if the comparison was less or equal, then copies 99 to d2, then calls another routine, then returns.
- `process_pattern_data`: Copies byte values from a lookup table to a destination buffer using indexed addressing, with multiple iterations over a fixed number of elements.
- `copy_pattern_data`: Copies byte values from a lookup table to a destination buffer using indexed addressing, with multiple iterations over a fixed number of elements and specific offset calculations.
- `transfer_pattern_data`: Transfers byte values from a lookup table to a target memory area using indexed addressing and decrementing loop counters, performing similar operations as routine R7 but with different starting addresses.
- `clear_pattern_data`: Writes zero values to specific memory locations in a patterned manner, with multiple iterations over a fixed number of elements and specific offset calculations.
- `update_counter_and_set_registers`: Checks a global counter value and updates it if conditions are met, then sets several register values in a data structure with specific immediate values and calculated addresses.
- `update_game_state`: Updates game state variables based on conditional checks involving global flags and counters, modifying screen-related parameters and calling another routine for further processing.
- `manage_timer_countdown`: Manages a countdown timer by decrementing a counter and performing different actions based on the remaining value, including calling another routine and updating memory locations with specific values.
- `handle_secondary_timer`: Handles a secondary countdown timer by decrementing a counter and performing conditional operations based on the remaining value, including calling another routine and updating memory locations with specific values.
- `clear_screen_flag`: Clears a screen flag in a global variable and sets bit 3 of the status byte at offset 34 of the structure in a6, then returns.
- `frag_bset`: Short code fragment that sets bit d6 of the memory at a0, then sets bit d6 of the memory at a2, then sets bit d6 of the memory at a4, then sets bit d6 of the memory at a6, then sets bit d6 of the memory at a0 (advancing a0), then sets bit d6 of the memory at a2 (advancing a2).
- `frag_move_bsr_rts`: Short code fragment that copies 1 to d0, then calls another routine, then copies 2 to d0, then calls another routine, then copies 3 to d0, then calls another routine, then copies 4 to d0, then calls another routine, then returns.
- `update_position_coordinates`: Updates position coordinates based on comparison results between multiple variables, modifying data structures and calling another routine for further processing.
- `set_tile_coordinates`: Calculates tile coordinates based on input parameters and stores them in a data structure, setting specific values for width, height, and position.
- `compare_and_process_values`: Compares values from memory locations and performs conditional operations including calls to other routines, with different execution paths based on comparison results.
- `modify_color_bits`: Modifies color bits in a memory area by masking and combining values from registers with existing data at multiple offsets.
- `initialize_tile_data`: Initializes tile data by setting specific memory locations to zero or input values, processing multiple data structures in sequence.
- `update_beaver_positions_2`: Updates beaver position coordinates by calculating differences from reference values, applying bit masking operations, and adjusting counter values based on boundary checks.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies 255 to the memory at an offset from a5, then copies 0 to the memory at an offset from a5, then copies 15 to the memory at an offset from a5, then copies 0 to the memory at an offset from a5, then copies 61828 to the memory at an offset from a5, then returns.
- `clear_memory_blocks_2`: Clears memory blocks by setting multiple word values to zero across several data structures using a loop counter and pointer arithmetic.
- `apply_bit_masking`: Applies bit masking operations to memory locations by calculating offsets, performing bitwise AND operations, and iterating through data structures.
- `update_collision_data`: Updates collision detection data by comparing coordinates with predefined values and setting color registers when conditions are met.
- `clear_byte_fields`: Clears byte values at specific offsets in two memory regions using a loop indexed by a word value, then performs conditional operations based on a global variable's state.
- `frag_moveq_lea_bsr_movea_rts`: Short code fragment that loads 14 into d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads 0 into d0, then loads the address of a fixed memory address into a0, then copies a0 to a1, then calls another routine, then returns.
- `frag_move_lea_bsr_moveq_rts`: Short code fragment that copies 7 to d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads 0 into d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `handle_game_state`: Handles game state transitions by calculating jump table indices, performing memory operations, and calling other routines based on input parameters.
- `check_condition_and_return`: Checks a condition against a memory value and returns immediately if they match, otherwise continues execution to set a return value.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `initialize_video_mode`: Sets up video display registers and initializes hardware control bytes, then enters a loop waiting for specific input flags before proceeding with further hardware configuration and data processing.
- `loop_with_conditions`: Contains a loop that decrements a counter until it reaches zero, with conditional branches based on comparison results and additional operations performed during each iteration.
- `frag_dbra_move_bmi_ori_andi_rts`: Short code fragment that loops back while counting down d7, then copies the top of the stack to d0, then branches if the last result was negative, then merges 136 into the memory at an offset from a4, then masks the memory at an offset from a4 with 247, then returns.
- `frag_andi_nop_ori_move`: Short code fragment that masks the memory at an offset from a4 with 254, then pauses for one no-operation step (2 times in a row), then merges 1 into the memory at an offset from a4, then copies 2404 to d0.
- `frag_move_lsr_btst_beq_rts`: Short code fragment that copies d0 to the memory at an offset from a3, then shifts d0 right by 8, then copies d0 to the memory at an offset from a3, then tests bit 1 of the memory at an offset from a3, then branches if the last result was zero, then returns.
- `process_input_flags`: Processes input flags by checking bit conditions, updating memory values, and performing conditional jumps based on the results.
- `process_data_block`: Processes a block of data by reading pairs of longwords, applying bitwise operations with a mask, and storing the results in a destination buffer while updating a checksum.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_cmpi_bne_move_moveq_lea_jsr_rts`: Short code fragment that compares the memory at an offset from a6 with 0, then branches if the last result was not zero, then copies 0 to the memory at an offset from a6, then loads 0 into d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `fill_memory_block`: Fills a memory block with zeros and updates a global variable with a pointer to the block, repeating this process a specific number of times.
- `initialize_hardware_registers`: Initializes hardware registers by writing specific values to CIA and custom chip registers, setting up interrupt configurations and audio volume controls.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_move_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then copies 8192 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `update_audio_state`: Increments a byte counter at offset 34 of a global structure and conditionally clears it based on comparisons with values from memory, then performs conditional branches based on global flags.
- `update_audio_channels`: Updates audio channel registers based on global state and table lookups, modifying sound parameters for beaver movement simulation.
- `update_beaver_state_3`: Processes position and movement data for a beaver structure, updating coordinates and state flags based on input values and lookup tables.
- `frag_move_ori_rte`: Short code fragment that copies d0 to the stack, then copies 39128 to a fixed memory address, then copies a fixed memory address to d0, then copies 2 to a fixed memory address, then copies a location in the code to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then copies the top of the stack to d0, then copies 8192 to a fixed memory address, then returns from the exception.
- `frag_movem_move_bsr_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then calls another routine, then restores saved registers from the stack, then copies 8192 to a fixed memory address, then returns from the exception.
- `update_audio_parameters`: Updates audio parameters by modifying register values, handling conditional logic based on global flags, and managing audio channel configurations.
- `process_position_value`: Reads a value from a structure, performs bitwise operations and conditional checks based on its lower nibble, updates a position value in the structure, and stores the result at a specific offset.
- `update_position_value`: Reads a value from a structure, performs bitwise operations and conditional checks based on its lower nibble, updates a position value in the structure, and stores the result to another location.
- `lookup_position_value`: Performs a lookup operation using a table indexed by structure values, compares the result with a position value, and updates a structure field based on the comparison results.
- `update_position_and_lookup`: Updates a position value based on a velocity, clamps it within bounds, and performs a table lookup to determine a resulting value which is then stored at a specific offset.
- `calculate_movement`: Processes a byte value from a structure, applies bitwise operations and table lookups based on another byte value, multiplies the result by a nibble from a third byte, shifts the product right by seven bits, adds or subtracts this from a word value depending on a sign bit, then stores the result in a memory location.
- `process_input_byte`: Reads a byte value from a structure, applies bitwise operations and table lookups based on another byte value, multiplies the result by a constant, and stores the result back into the structure.
- `store_nibble_from_byte`: Extracts the lower nibble of a byte value from a structure and stores it at a specific offset in the same structure.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `initialize_memory_block`: Clears a memory block from a specific address up to another address by writing zero values to each location, then performs several routine calls and updates memory locations with specific values before returning.
- `frag_move_bsr_beq_bra_rts`: Short code fragment that copies 16945 to d0, then calls another routine, then branches if the last result was zero, then copies 2 to d0, then calls another routine, then jumps to another point in the code, then returns.
- `frag_jsr_bsr_move_dbra_rts`: Short code fragment that calls another routine (2 times in a row), then copies a fixed memory address to d7, then copies d7 to the stack, then calls another routine, then copies the top of the stack to d7, then calls another routine, then loops back while counting down d7, then returns.
- `swap_and_store_values`: Swaps byte order of a value and stores multiple modified versions of it into a fixed memory location, performing arithmetic operations to calculate offsets.
- `blit_pattern_copy`: Copies pattern data using bit block transfer operations with multiple iterations, configuring graphics hardware registers for display output and waiting for DMA completion.
- `decode_compressed_data`: Decompresses compressed data from a source buffer to a destination buffer using a custom encoding format that includes literal bytes, repeated sequences, and offset-based references.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 128 to d0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `process_command_queue`: Processes commands from a queue by reading command values and updating structure pointers based on command type, with specific handling for different command codes and memory operations.
- `setup_audio_channel`: Configures audio channel registers with values derived from a parameter, sets up DMA and interrupt control bits, and writes data to audio channel memory locations.
- `increment_nibbles`: Increments individual nibbles of a 16-bit value, handling high, middle, and low nibbles independently with specific carry propagation rules.
- `decrement_nibbles`: Decrements individual nibbles of a 16-bit value, handling high, middle, and low nibbles independently with specific borrow propagation rules.
- `calculate_audio_parameter`: Processes input values to compute an audio parameter by applying arithmetic operations and bounds checking, then stores the result in a memory location.
- `adjust_value_range`: Performs arithmetic operations on register values and memory contents to compute a new value, clamps it within specific bounds, and writes it to a global variable.
- `frag_move_cmp_beq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a6, then branches if the last result was zero, then returns.
- `clear_memory_blocks_3`: Fills two memory blocks with zero values by iterating through them in chunks of four 32-bit words each, using a loop counter.
- `frag_moveq_movea_move_dbra_rts`: Short code fragment that loads 0 into d0, then copies an address to a1, then copies 20480 to d1, then copies d0 to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `frag_move_rts_2`: Short code fragment that copies 110 to the memory at an offset from a6, then copies 210 to the memory at an offset from a6, then copies 50 to the memory at an offset from a6 (2 times in a row), then copies 61188 to the memory at an offset from a6, then returns.
- `copy_data_with_offset`: Calculates an address offset from a table, copies data from that location to another memory area, and updates global variables with the calculated addresses.
- `initialize_hardware`: Sets up hardware registers including interrupt and DMA control, clears color table entries, configures display registers, and initializes various game state variables before starting the main game loop.
- `handle_game_loop`: Manages game state by updating counters, handling conditional logic based on timer values, calling other routines for audio and display updates, and managing interrupt control registers.
- `update_timer_values`: Decrements timer counters and updates various game state values based on conditions, including setting new timer values and updating flags when timers reach zero.
- `process_graphics_data`: Processes graphics data by performing arithmetic operations on input values to determine a parameter, then copies structured data to memory locations based on that parameter.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 30 to d0, then copies the memory at a0 (advancing a0) to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then returns.
- `frag_lea_move_dbra_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 15 to d0, then copies the memory at a0 (advancing a0) to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then returns.
- `copy_word_array`: Copies 16 words from one memory location to another in a sequential manner, advancing both pointers with each iteration of the loop.
- `swap_and_update_positions`: Swaps two 32-bit values at offsets 14 and 18 of the structure in a6, then swaps values at offsets 30 and 34, updates a counter at offset 64, and writes computed coordinates to memory locations pointed to by a0 and a1.
- `write_coordinate_pairs`: Writes a series of 16-bit coordinate pairs to memory locations starting at a0, with each pair incremented by 40 from the previous one, using a fixed base value of a fixed address.
- `frag_bsr_jsr_lea_tst_bne_rts`: Short code fragment that calls another routine (6 times in a row), then loads the address of a fixed memory address into a5, then tests the memory at a5, then branches if the last result was not zero, then returns.
- `initialize_structure_entries`: Initializes three consecutive structure entries with specific byte and word values, including a pointer loaded from a global variable and a constant value.
- `initialize_structure_entries_partially`: Initializes three consecutive structure entries with specific byte and word values, similar to R3 but sets the first byte of the third entry to zero instead of one.
- `frag_bsr_jsr_lea_tst_bne_rts_2`: Short code fragment that calls another routine (5 times in a row), then loads the address of a fixed memory address into a5, then tests the memory at a5, then branches if the last result was not zero, then returns.
- `initialize_globals`: Sets specific byte and longword values in a global data structure starting at offset 62084, then repeatedly calls two routines until a condition in the structure becomes false, and finally restores saved registers before returning.
- `initialize_structure_entries_with`: Initializes three consecutive structure entries with specific byte and word values, including negative constants and a pointer loaded from a global variable.
- `initialize_graphics_structures`: Initializes three graphics data structures by setting specific byte values and memory addresses, then repeatedly calls other routines until a global variable becomes zero, after which it calls another routine and returns.
- `initialize_structure_2`: Initializes a data structure starting at a memory location by setting specific byte values at fixed offsets and copying a long word from another location.
- `initialize_and_process`: Initializes a memory structure with specific byte and long word values, then repeatedly calls routines until a condition in the structure is met.
- `update_counters`: Iterates through a data structure, decrements or increments counter values based on conditions, and calls another routine when certain thresholds are reached.
- `interpolate_and_store_values`: Processes a sequence of 16-bit values by applying interpolation calculations based on a counter and stores the results in another memory location, looping until the counter reaches zero.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 0 into d0, then loads 63 into d1, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `frag_cmpi_bne_movea_move_rts`: Short code fragment that compares the memory at an offset from a6 with 1, then branches if the last result was not zero, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a6 to the memory at a0 (advancing a0), then copies a0 to the memory at an offset from a6, then returns.
- `read_joystick_input`: Checks a condition in a structure and either reads a byte from a buffer or reads from a hardware joystick register, then processes the input value by shifting and combining it with another value from the structure before storing the result.
- `process_joystick_input`: Processes joystick input from CIAA_PRA by applying bitwise operations to generate a transformed value that combines input state with hardware register status.
- `frag_lea_move_ori_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 136 to the memory at an offset from a0, then merges 1 into the memory at an offset from a0, then copies 48942 to a fixed memory address, then copies 49160 to a fixed memory address, then returns.
- `read_and_process_input`: Reads input from CIAA_PRA and CIAA_SDR registers, applies bit rotation and negation to generate a new input state, then writes this state to memory while managing interrupt flags.
- `read_button_states`: Reads button states from hardware registers and updates boolean flags in memory based on whether specific bits are set or cleared in the input values.
- `frag_move_jsr_rts_2`: Short code fragment that copies 0 to the memory at an offset from a6 (2 times in a row), then calls another routine, then copies 0 to the memory at an offset from a6 (4 times in a row), then returns.
- `frag_lea_moveq_move_addi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 0 into d0, then loads 0 into d1, then copies 511 to d7, then copies d0 to the memory at a0 (advancing a0), then adds 160 to d0, then loops back while counting down d7, then returns.
- `fill_color_tables`: Fills three memory tables with incrementing 16-bit values, starting from zero and adding fixed increments to each subsequent value, for a total of 128 entries in each table.
- `initialize_pattern_table`: Fills a memory area with alternating word values starting from -2, incrementing by 2 for each row, and sets the first word of each row to zero while incrementing by 4096 for each column.
- `frag_move_bra_4`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_11`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_12`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1 (4 times in a row), then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 0 into d6, then copies d6 to the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 0 into d6, then copies d6 to the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `frag_moveq_move_bra_3`: Short code fragment that loads 0 into d6, then copies d6 to the memory at an offset from a1 (4 times in a row), then jumps to another point in the code.
- `frag_bset_bclr_move_bra`: Short code fragment that sets bit 0 of d0, then clears bit 1 of d0, then copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_13`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then copies a2 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_subq_beq_movea_bra`: Short code fragment that subtracts 1 from the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to a2, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at a2 (advancing a2) to a2, then jumps to another point in the code.
- `frag_bset_bclr_move_bra_2`: Short code fragment that sets bit 1 of d0, then clears bit 0 of d0, then copies the memory at a2 (advancing a2) to the memory at an offset from a1 (3 times in a row), then jumps to another point in the code.
- `frag_bset_bclr_move_bra_3`: Short code fragment that sets bit 1 of d0, then clears bit 0 of d0, then copies the memory at a2 (advancing a2) to the memory at an offset from a1 (3 times in a row), then jumps to another point in the code.
- `frag_move_movea_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d2, then copies a2 to the memory at an offset from a1, then copies d2 to a2, then jumps to another point in the code.
- `frag_movea_bra_2`: Short code fragment that copies the memory at an offset from a1 to a2, then jumps to another point in the code.
- `process_indexed_data`: Reads data from two memory locations using indexed addressing, performs a conditional branch based on the sign of a value, and then loads another value from memory to continue processing.
- `frag_lea_movea_move_jmp`: Short code fragment that loads the address of a fixed memory address into a3, then copies an indexed entry from a3 to a3, then copies an indexed entry from a3 to d6, then copies a location in the code to a3, then jumps to the address in a3.
- `frag_exg_ori_cmp_blt_bra`: Short code fragment that exchanges d1 and d4, then merges 74 into d0, then merges 80 into d0, then merges 86 into d0, then merges 92 into d0, then compares d3 with d6, then branches if the comparison was less, then jumps to another point in the code.
- `frag_cmp_ble_bra`: Short code fragment that compares d3 with d6, then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_cmp_beq_bra`: Short code fragment that compares d3 with d6, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmp_bge_bra`: Short code fragment that compares d3 with d6, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_movea_bra_3`: Short code fragment that copies d2 to a2, then jumps to another point in the code.
- `frag_move_bra_14`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_or_bra`: Short code fragment that merges the memory at a2 (advancing a2) into d0, then jumps to another point in the code.
- `frag_move_not_and_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d2, then inverts d2, then masks d0 with d2, then jumps to another point in the code.
- `frag_move_bra_15`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then copies 1 to the memory at an offset from a1, then copies 0 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_bset_move_bra`: Short code fragment that sets bit 2 of d0, then copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_movea_jsr_bra`: Short code fragment that copies the memory at a2 (advancing a2) to a3, then calls the routine whose address is in a3, then jumps to another point in the code.
- `frag_bset_move_bra_2`: Short code fragment that sets bit 18 of d0, then copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_16`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a6, then jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_jsr_move_and_add_bset_bclr_bra`: Short code fragment that calls another routine, then copies the memory at an offset from a6 to d2, then masks d2 with the memory at a2 (advancing a2), then adds the memory at a2 (advancing a2) to d2, then copies d2 to the memory at an offset from a1, then sets bit 0 of d0, then clears bit 1 of d0, then jumps to another point in the code.
- `update_sprite_coordinates`: Reads sprite coordinate data from a source pointer, adds values from a global table to X and Y coordinates, stores the updated coordinates in a destination pointer, and sets the final word of the structure to -1.
- `update_sprite_state`: Updates sprite state and coordinates based on calculated values from a global table, while adjusting memory pointers and decrementing counters.
- `frag_move_beq_movea_ori_bra`: Short code fragment that copies the memory at an offset from a1 to d2, then branches if the last result was zero, then copies d2 to a3, then merges 130 into the memory at a3, then jumps to another point in the code.
- `initialize_sprite_data`: Loads a memory address from a global table, checks if a word value equals zero, and branches to another routine if it does.
- `frag_move_bra_17`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1 (5 times in a row), then jumps to another point in the code.
- `frag_move_bra_18`: Short code fragment that copies the memory at a2 (advancing a2) to d3, then copies 1 to an indexed entry from a6, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d3, then clears an indexed entry from a6, then jumps to another point in the code.
- `frag_move_tst_beq_movea_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d3, then copies the memory at a2 (advancing a2) to d4, then tests an indexed entry from a6, then branches if the last result was zero, then copies d4 to a2, then jumps to another point in the code.
- `frag_move_tst_bne_movea_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d3, then copies the memory at a2 (advancing a2) to d4, then tests an indexed entry from a6, then branches if the last result was not zero, then copies d4 to a2, then jumps to another point in the code.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a3, then copies 1 to the memory at an offset from a3, then copies 1 to the memory at an offset from a1, then copies a1 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bra_19`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_bclr_move_bra`: Short code fragment that clears bit 11 of d0, then clears bit 10 of d0, then clears bit 12 of d0, then copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bset_bclr_bra`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then sets bit 11 of d0, then clears bit 10 of d0, then clears bit 12 of d0, then copies 0 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_jsr_move_moveq_cmp_bls_bra_movea`: Short code fragment that calls another routine, then copies the memory at a2 (advancing a2) to d2, then loads 0 into d3, then copies the memory at an offset from a6 to d3, then compares d3 with the memory at a2 (advancing a2), then branches if the comparison was lower or same (unsigned), then jumps to another point in the code, then copies d2 to a2, then jumps to another point in the code.
- `frag_move_bra_20`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_21`: Short code fragment that copies the memory at a2 (advancing a2) to d4, then copies the memory at a2 (advancing a2) to an indexed entry from a1, then jumps to another point in the code.
- `frag_move_bra_22`: Short code fragment that copies the memory at a2 (advancing a2) to d4, then copies the memory at a2 (advancing a2) to an indexed entry from a1, then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a3, then copies 0 to the memory at an offset from a3 (2 times in a row), then copies 0 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_addq_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d2, then adds 1 to an indexed entry from a6, then jumps to another point in the code.
- `update_sprite_condition`: Sets a bit in a register, loads values from memory locations, performs comparisons, and branches based on the comparison results.
- `frag_lea_move_bra_3`: Short code fragment that loads the address of the memory at an offset from a4 into a4, then copies a4 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bra_23`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_beq_movea_ori_bra_2`: Short code fragment that copies the memory at an offset from a1 to d2, then branches if the last result was zero, then copies d2 to a3, then merges 128 into the memory at a3, then jumps to another point in the code.
- `frag_move_bclr_bset_bra`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then clears bit 11 of d0, then clears bit 10 of d0, then sets bit 12 of d0, then copies 0 to the memory at an offset from a1, then jumps to another point in the code.
- `update_bcd_counters`: Increments multiple counters in a data structure, performs binary coded decimal adjustments on byte values, and updates other counters based on comparison conditions.
- `perform_bcd_subtraction`: Loads an address from a pointer, calculates memory locations using offsets, and performs binary coded decimal subtraction operations on bytes in two memory areas before branching to another routine.
- `frag_addq_move_lea_jmp`: Short code fragment that adds 1 to the memory at an offset from a6, then copies 1 to the memory at an offset from a6, then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `initialize_graphics_data_3`: Writes fixed byte and long values to multiple memory locations in a structure, then sets specific memory addresses with calculated values before branching to another routine.
- `process_sprite_data`: Sets bits in registers, loads data from memory locations, performs bitwise operations, and stores the results into a data structure while updating pointers and counters through a loop.
- `frag_bset_bra`: Short code fragment that sets bit 24 of d0, then jumps to another point in the code.
- `frag_move_bra_24`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_movem_jsr_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d2, then saves registers on the stack, then copies d2 to the memory at an offset from a6, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_move_bra_25`: Short code fragment that copies the memory at a2 (advancing a2) to d2, then copies d2 to the memory at an offset from a6, then jumps to another point in the code.
- `update_sprite_states`: Iterates through a list of sprite structures, updating their states and coordinates based on calculated values from a global table, while applying boundary checks and conditional updates to position and velocity data.
- `update_sprite_flags`: Updates sprite flag bits based on calculated values from a global table, then clears specific flags in the sprite structure and returns.
- `frag_cmp_ble_bra_2`: Short code fragment that compares d2 with the memory at an offset from a1, then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_cmp_beq_bra_2`: Short code fragment that compares d2 with the memory at an offset from a1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmp_bge_bra_2`: Short code fragment that compares d2 with the memory at an offset from a1, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_cmp_bgt_bra`: Short code fragment that compares d2 with the memory at an offset from a1, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_cmp_bne_bra`: Short code fragment that compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_cmp_blt_bra`: Short code fragment that compares d2 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `frag_cmp_ble_bra_3`: Short code fragment that compares d2 with the memory at an offset from a1, then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_cmp_beq_bra_3`: Short code fragment that compares d2 with the memory at an offset from a1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmp_bge_bra_3`: Short code fragment that compares d2 with the memory at an offset from a1, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_cmp_bgt_bra_2`: Short code fragment that compares d2 with the memory at an offset from a1, then branches if the comparison was greater, then jumps to another point in the code.
- `update_sprite_position_3`: Updates sprite position coordinates based on calculated values from a global table, then clears specific flags in the sprite structure and branches to another routine.
- `update_position_and_velocity`: Updates position and velocity values in a structure, applies boundary checks to limit values, and conditionally calls external routines based on bit flags in a register.
- `frag_move_lea_subq_bge_rts`: Short code fragment that copies the memory at an offset from a6 to d7, then loads the address of a fixed memory address into a0, then subtracts 1 from d7, then branches if the comparison was greater or equal, then returns.
- `copy_transformed_values`: Copies transformed data from one memory location to another, updates multiple fields with calculated values, and sets a flag to indicate completion of the operation.
- `frag_move_lea_subq_bge_rts_2`: Short code fragment that copies the memory at an offset from a6 to d7, then loads the address of a fixed memory address into a0, then subtracts 1 from d7, then branches if the comparison was greater or equal, then returns.
- `reset_transformed_values`: Resets transformed data values in a structure by subtracting stored values from corresponding position fields and clears a flag indicating the operation's status.
- `initialize_structure_array`: Initializes an array of structures with default values, sets up pointers and offsets, and populates memory locations with calculated addresses and data.
- `frag_lea_move_moveq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 10111 to d0, then loads 0 into d1, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_move_lea_movea_addq_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then copies d0 to the memory at an offset from a0, then adds 4 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_moveq_move_rts`: Short code fragment that loads 0 into d3, then copies d3 to the memory at a1, then copies d3 to the memory at an offset from a1 (4 times in a row), then returns.
- `manage_memory_queue`: Manages a memory queue by decrementing counters, checking for completion conditions, and transferring data between memory locations when the queue is active.
- `process_data_with_flag`: Processes data from a memory location only if a flag is set, updates the flag to zero, and calls another routine to handle the processed data.
- `process_game_objects`: Iterates through a list of game objects, updates their state based on bit flags and counters, and handles collision detection by calling other routines.
- `extract_and_store_coordinates`: Extracts coordinate values from a memory location using bit shifting and indexing, converts byte values to word values, and stores them in specific memory locations.
- `frag_movea_move_rts`: Short code fragment that copies the memory at an offset from a6 to a4, then copies a3 to the memory at a4 (advancing a4), then copies d5 to the memory at a4 (advancing a4), then copies d6 to the memory at a4 (advancing a4), then copies a4 to the memory at an offset from a6, then copies 65535 to the memory at a4, then returns.
- `update_random_seed`: Updates a random seed value using multiplication and addition operations with fixed constants, and stores the result back to the same memory location.
- `update_random_state`: Updates a global random number generator state using bitwise operations and rotates the state value.
- `update_beaver_state_2`: Reads a flag from a structure, and if it's set to 1, clears a byte and a word in the same structure, then copies the original byte value to another location in the structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `tiny_move_move_rts`: Small routine of 3 instructions that copies 10 to d0, then copies 1 to d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compare_and_set_state`: Compares two word values from different memory locations after right-shifting them by four bits.
- `set_movement_parameters`: Sets several parameters in a game object structure based on a condition from a global memory location.
- `add_bcd_values`: Performs binary-coded decimal addition on two bytes from memory locations.
- `frag_move_neg_addi_jmp`: Short code fragment that copies the memory at an offset from a1 to d3, then negates d3, then copies d3 to the memory at an offset from a1, then adds 16 to d3, then copies d3 to the memory at an offset from a1, then jumps to another point in the code.
- `check_beaver_collision`: Tests vertical position boundaries of a beaver object against global limits, skips update if collision is detected, otherwise clears a specific bit in the object's status and updates its pointer.
- `frag_cmpi_beq_movem_move_jsr_rts`: Short code fragment that compares the memory at an offset from a6 with 7, then branches if the last result was zero, then saves registers on the stack, then copies 7 to the memory at an offset from a6, then calls another routine, then restores saved registers from the stack, then copies an address to the memory at an offset from a0, then returns.
- `set_velocity_and_status`: Sets velocity and status flags in a structure based on comparisons with global values, and updates movement parameters accordingly.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### logged disk load from disk.1

- `setup_dma_control`: Sets up DMA control registers by moving data between addresses, issuing a trap instruction, and configuring system status and hardware registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `initialize_display`: Sets up display hardware registers by copying color and DMA configuration data, then clears a memory region and copies data from a source buffer to a destination address.

### disk.2:chunks 1902-2276 (bytes 486912-582912)#unpacked (raw code file, load address unknown)

- `update_flags`: Modifies flags in a data structure by setting specific bits and updates a global variable with a byte value from another location.

### disk.2:chunks 2832-3442 (bytes 724992-881408)#unpacked (raw code file, load address unknown)

- `set_bit_flag`: Sets a specific bit in a byte array based on an input value and copies data from another memory location.

### disk.3:chunks 1492-1866 (bytes 381952-477952)#unpacked (raw code file, load address unknown)

- `modify_byte_value`: Sets specific bits in a byte and returns the result of a bitwise OR operation between the input and a constant.

### disk.3:chunks 2066-2454 (bytes 528896-628480)#unpacked (raw code file, load address unknown)

- `set_flag_bits`: Sets bits 2, 4, 6 and 7 of the byte pointed to by a0, then returns the byte in d0 with bit 0 set.

### disk.3:chunks 2456-2652 (bytes 628736-679168)#unpacked (raw code file, load address unknown)

- `set_bit_mask`: Sets specific bits in a 16-bit value located at a negative offset from a register, then copies a byte from one memory location to another.

### disk.3:chunks 3038-3228 (bytes 777728-826624)#unpacked (raw code file, load address unknown)

- `frag_ori_bsr`: Short code fragment that merges 15 into the memory at a6 (advancing a6), then merges 0 into d0, then merges 3 into d1, then merges 2 into d1, then merges 3 into d1, then calls another routine, then merges 86 into d3, then merges 16 into d3, then merges 86 into d3, then merges 190 into d4.
- `return_immediately`: Returns without performing any operation.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_moveq_add_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 40 to d0, then copies 255 to d1, then loads 0 into d2, then copies d2 to the memory at a0 (advancing a0), then adds d0 to d2, then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_dbra_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 141 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_sprites`: Writes a specific 16-bit value to multiple locations in a sprite control table and clears a series of sprite registers.
