# Game 2688 (amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02688). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1822732 top-level bytes in 42 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 20 of 20 units identical (bytes and relocations), 449 raw-word lines |
| Functions named and described | pass, 192 of 192 named (0 author symbols), 192 of 192 described (83 by rule, 96 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1027 of 1027 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 5120 bytes, 24 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3969 of 3970 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 27056 |
| code | 35566 |
| data | 1620647 |
| padding | 199 |
| unused | 139264 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf:bootblock | 1 | 20 | 2 |
| Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf:bootblock | 1 | 10 | 1 |
| logged disk load from Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf boot-block load | 1 | 92 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3557 | 161 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf bytes 721408-721920 (code never loaded by a reference run) | 1 | 35 | 2 |
| Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf bytes 724480-726016 (code never loaded by a reference run) | 1 | 198 | 3 |
| Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf bytes 736768-737280 (code never loaded by a reference run) | 1 | 62 | 7 |
| Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf bytes 721408-721920 (code never loaded by a reference run) | 1 | 35 | 2 |
| Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf bytes 724480-726016 (code never loaded by a reference run) | 1 | 198 | 3 |
| Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf bytes 736768-737280 (code never loaded by a reference run) | 1 | 62 | 7 |

## Cases handled

- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1563 non-empty blocks: matched against track-loaded segments
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1681 non-empty blocks: matched against track-loaded segments
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: the boot block reads 18432 bytes from disk offset 878592 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpc01): 1022 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 73 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 23 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 4 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: bytes 721408-721920 look like code no run loaded: recovered position-independently (load address unknown)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: bytes 724480-726016 look like code no run loaded: recovered position-independently (load address unknown)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: bytes 736768-737280 look like code no run loaded: recovered position-independently (load address unknown)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: bytes 721408-721920 look like code no run loaded: recovered position-independently (load address unknown)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: bytes 724480-726016 look like code no run loaded: recovered position-independently (load address unknown)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: bytes 736768-737280 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (4 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (6 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (5 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (8 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: runtime segment an address (play-lgpc01) +4B58
- self-modifying code at an address (2 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address (play-lgpc01)): both forms recovered; writer: runtime segment an address (play-lgpc01) +4B58
- self-modifying code at an address (36 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500-unpk00)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (3 bytes change between runtime segment an address (play-rs-m1500-unpk00) and runtime segment an address (play-lgpc01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-lgpc01) and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate, 1 displacement, 1 immediate+address
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: 4 logged loads cover 20992 bytes of the image
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: 28 track-loaded blocks found in recovered runtime segments and classified through them
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: blocks 1419-1419 (bytes 726528-727040) outside the filesystem hold data, not code (opcode density 0.059, entropy 5.90)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: blocks 1428-1428 (bytes 731136-731648) outside the filesystem hold data, not code (opcode density 0.043, entropy 5.53)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: blocks 1442-1442 (bytes 738304-738816) outside the filesystem hold data, not code (opcode density 0.059, entropy 4.37)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: blocks 1444-1447 (bytes 739328-741376) outside the filesystem hold data, not code (opcode density 0.034, entropy 4.26)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: blocks 1504-1517 (bytes 770048-777216) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.02)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: blocks 1520-1601 (bytes 778240-820224) hold a SC: StoneCracker v2.92, v2.99 stream (41984 -> 40960 bytes)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: blocks 1604-1620 (bytes 821248-829952) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.60)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: blocks 1622-1640 (bytes 830464-840192) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.02)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: blocks 1642-1700 (bytes 840704-870912) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.51)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 1 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf: blocks 1704-1704 (bytes 872448-872960) hold ASCII text
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: 3 logged loads cover 2560 bytes of the image
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: 28 track-loaded blocks found in recovered runtime segments and classified through them
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: blocks 2-1407 (bytes 1024-720896) hold 27 packed streams (C: Compact, F: Freeze/Melt 1.x, SC: StoneCracker v2.92, v2.99) found by scanning, 96% of the bytes
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: blocks 1419-1419 (bytes 726528-727040) outside the filesystem hold data, not code (opcode density 0.059, entropy 5.90)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: blocks 1428-1428 (bytes 731136-731648) outside the filesystem hold data, not code (opcode density 0.043, entropy 5.53)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: blocks 1442-1442 (bytes 738304-738816) outside the filesystem hold data, not code (opcode density 0.059, entropy 4.37)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: blocks 1444-1447 (bytes 739328-741376) outside the filesystem hold data, not code (opcode density 0.034, entropy 4.26)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: blocks 1504-1517 (bytes 770048-777216) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.02)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: blocks 1520-1601 (bytes 778240-820224) hold a SC: StoneCracker v2.92, v2.99 stream (41984 -> 40960 bytes)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: blocks 1604-1620 (bytes 821248-829952) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.60)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: blocks 1622-1640 (bytes 830464-840192) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.02)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: blocks 1642-1700 (bytes 840704-870912) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.51)
- amoeba strip 69 (1991)(muffbusters)[cr m12][t +2 legend](disk 2 of 2)/Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf: blocks 1704-1704 (bytes 872448-872960) hold ASCII text
- 3 packed track region(s), 685056 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_graphics_system` (runtime segment an address (play-lgpc01)): Sets up graphics hardware registers including interrupt and DMA control, configures custom chip registers with specific values, and initializes display-related memory locations. Kind: disk hardware check. Pass path: The routine initializes hardware registers (ADKCON, CIAB_PRB) and performs a series of I/O operations that likely verify the presence of specific hardware or disk characteristics. If the check passes, it continues execution normally; if not.
- `initialize_hardware` (runtime segment an address (play-lgpc01)): Configures several hardware registers including DMA control, CIA port B, and performs a bit test loop on CIA port A before returning. Kind: disk hardware check. Pass path: tst.l d2; beq.b an address (or an address) - continues execution after branch, indicating successful check.
- `memory_table_setup` (runtime segment an address (play-lgpc01)): Initializes various memory locations with specific values, sets up table entries for different addresses, configures CIA registers, and returns after completing initialization. Kind: disk hardware check. Pass path: CIAB_PRB is read and compared against expected values; if match, execution continues normally, otherwise a trap or jump to error handler occurs.
- `input_processing` (runtime segment an address (play-lgpc01)): Reads input from a hardware register, processes bit rotations, updates lookup tables, performs conditional updates to memory locations, and sets interrupt request flags before returning. Kind: disk hardware check. Pass path: The routine reads from CIAB_PRB (disk hardware), processes bit patterns, and writes to memory locations that suggest a track or sector validation. A successful check would proceed without triggering an error condition, likely by ensuring th.

## Functions


### Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf:bootblock

- `frag_bsr_lea_move_dbra_jmp`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a3, then copies 1023 to d0, then copies the memory at a2 (advancing a2) to the memory at a3 (advancing a3), then loops back while counting down d0, then jumps to another point in the code.
- `initialize_io_request`: Sets up an I/O request structure with specific command codes and values, then performs two I/O operations using the exec library, and finally calls a function at a fixed address.

### Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### logged disk load from Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_state`: Initializes game state variables by setting specific values in global memory locations, then enters a loop that processes input conditions and updates counters based on comparisons with table data.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a4, then calls another routine, then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a4, then calls another routine, then returns.
- `check_multiple_signatures`: Repeatedly calls a signature verification routine with different memory locations to validate multiple signature segments.
- `check_signature`: Compares bytes from a pointer with the sequence 'muftbusteres' and sets a global variable to 254 if the sequence matches.
- `frag_movea_move_bsr_rts`: Short code fragment that copies an address to a1, then copies 1024 to a0, then copies an address to d0, then calls another routine (2 times in a row), then copies 1 to a fixed memory address, then returns.
- `update_game_state`: Updates game state variables based on indexed table access and performs conditional operations depending on current state values, including handling specific state transitions and calling configuration routines.
- `initialize_rendering_2`: Sets up rendering parameters by loading specific values into registers and memory locations, then calls several subroutines to configure graphics hardware and prepare display lists.
- `initialize_rendering`: Sets up rendering parameters by loading specific values into registers and memory locations, then calls several subroutines to configure graphics hardware and prepare data structures for display.
- `check_and_copy_data`: Compares two global variables and copies data between memory locations based on their equality or specific value conditions, then calls another routine before returning.
- `update_display_state`: Manages display state updates by processing memory values, performing arithmetic operations on coordinates, and calling routines to handle graphics rendering while checking conditional flags.
- `frag_eori_cmpi_beq_bsr_bra_rts`: Short code fragment that exclusive-ors 255 into a fixed memory address, then compares a fixed memory address with 0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then calls another routine, then returns.
- `initialize_rendering_parameters`: Sets up rendering parameters including dimensions and memory addresses, then calls two initialization routines before returning.
- `configure_rendering_context`: Configures rendering parameters with specific values for dimensions and memory addresses, then calls two setup routines before returning.
- `frag_move_lea_bsr_rts`: Short code fragment that copies 0 to a fixed memory address, then copies 0 to d0, then copies 0 to d1, then loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then returns.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then calls another routine, then returns.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_cmpi_bne_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then compares a fixed memory address with 10, then branches if the last result was not zero, then returns.
- `frag_cmpi_bcs_rts`: Short code fragment that compares a fixed memory address with 3, then branches if the carry flag is set, then returns.
- `frag_move_andi_beq_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 255, then branches if the last result was zero, then returns.
- `frag_move_andi_beq_rts_2`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 65280, then branches if the last result was zero, then returns.
- `frag_movea_btst_bne_rts`: Short code fragment that copies a fixed memory address to a0, then tests bit 7 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_bsr_move_bra`: Short code fragment that calls another routine, then copies a fixed memory address to the memory at a0 (advancing a0), then calls another routine, then copies a fixed memory address to the memory at a0 (advancing a0), then jumps to another point in the code.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `start_copper_list_2`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `start_copper_list_3`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `start_copper_list_4`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `start_copper_list_5`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_bsr`: Short code fragment that calls another routine (2 times in a row).
- `frag_move_btst_beq_dbra_rts`: Short code fragment that copies 65280 to d0, then tests bit 6 of a fixed memory address, then branches if the last result was zero, then loops back while counting down d0, then returns.
- `check_input_values`: Compares values at specific global offsets with fixed constants and branches based on the results, then reads a word from another global location, masks it with 255, and returns if the result is non-zero.
- `frag_cmpi_beq_bsr_addi_rts`: Short code fragment that compares a fixed memory address with 559, then branches if the last result was zero, then calls another routine, then adds 1 to a fixed memory address, then returns.
- `frag_movea_move_clr_adda_dbra_rts`: Short code fragment that copies an address to a0, then copies 18 to d0, then clears the memory at a0 (advancing a0), then adds 2 to a0, then loops back while counting down d0, then returns.
- `frag_movea_move_clr_adda_dbra_rts_2`: Short code fragment that copies an address to a0, then copies 31 to d0, then clears the memory at a0 (advancing a0), then adds 2 to a0, then loops back while counting down d0, then returns.
- `frag_movea_move_clr_adda_dbra_rts_3`: Short code fragment that copies an address to a0, then copies 14 to d0, then clears the memory at a0 (advancing a0), then adds 2 to a0, then loops back while counting down d0, then returns.
- `frag_movea_move_clr_adda_dbra_rts_4`: Short code fragment that copies an address to a0, then copies 14 to d0, then clears the memory at a0 (advancing a0), then adds 2 to a0, then loops back while counting down d0, then returns.
- `frag_bsr_lea_move_tst_beq_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a3, then loads the address of a fixed memory address into a0, then calls another routine, then copies 20480 to d0, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `process_data_with_condition`: Executes a data processing routine, sets up pointers, performs a wait operation, then loops while checking a global flag.
- `handle_data_processing_loop`: Executes a data processing routine, sets up pointers, performs a wait operation, then loops while checking a global flag.
- `check_flag_and_loop`: Reads a global variable and branches back to itself if the value is zero, otherwise it returns.
- `check_and_loop`: Reads a global word variable and branches to the routine's end if it equals zero, otherwise calls another routine and loops back.
- `check_cell_flag`: Reads a word value from a global memory location and branches to the routine's entry point if the value is zero, otherwise it returns.
- `initialize_and_wait`: Initializes pointers to data tables and sets up a loop that waits for a condition in a global variable to become true before returning.
- `setup_and_loop_wait`: Configures memory pointers and enters a loop that continues until a specific global flag is cleared, then returns.
- `configure_and_poll`: Sets up table addresses and executes a polling loop that checks a global variable condition before returning.
- `load_and_process_loop`: Loads data pointers, performs bitfield operations, and loops while decrementing a counter until it reaches zero.
- `frag_dbra_rts`: Short code fragment that loops back while counting down d0, then returns.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 0 to a fixed memory address, then copies 63 to d7, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `process_and_update_values`: Tests a global flag and returns immediately if it's zero, otherwise processes data from two pointers by comparing and modifying values, updating multiple memory locations with bitwise operations, and looping through a counter.
- `frag_move_lea_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `update_cell_data`: Processes cell data by extracting and modifying bit fields from a source table, then storing the results back to the same table and another location.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies 8704 to the status register, then copies 32767 to a fixed memory address, then copies 49184 to a fixed memory address, then returns.
- `update_game_state_2`: Increments a global counter, saves and restores register states around calls to other routines, updates a game status flag, and configures an interrupt request register before returning.
- `save_and_restore_context`: Saves all general-purpose and address registers onto the stack, pushes a specific memory location onto the stack, loads another memory location into an address register, stores that address into a global variable, makes a system trap call, restores the global variable value from the stack, pops all registers from the stack, and returns with a cleared zero flag.
- `initialize_graphics_system`: Sets up graphics hardware registers including interrupt and DMA control, configures custom chip registers with specific values, and initializes display-related memory locations.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 6 of the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `decode_pattern_data`: Processes bit-stream data to generate pattern bytes, writing results to a buffer while managing control flow based on extracted bits and calling helper routines for value calculations.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_lsr_bne_move_roxr_addx_dbra`: Short code fragment that loads 0 into d0, then shifts d7 right by 1, then branches if the last result was not zero, then copies the memory just below a5 (moving a5 down) to d7, then rotates d7 right through the extend flag by 1, then adds d0 and the extend flag to d0, then loops back while counting down d1, then returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `update_coordinates`: Processes a loop that updates memory locations with calculated values based on input registers and a table lookup, then returns the original register values.
- `frag_movem_lea_move_mulu_movea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to d0, then multiplies d0 by the memory at a0 (advancing a0) (unsigned), then copies the memory at a0 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `execute_bitfield_operations`: Processes a sequence of bitfield operations by loading values from memory, performing multiplication, and calling a handler routine for each iteration.
- `loop_blitter_register_writes`: Saves registers d4-d7, a0-a1, and a5 on the stack, then loads a count from a local table into d7 and a value from offset 2 of that table into d4.
- `swap_registers_and_call_blitter`: Saves d5 on the stack, then performs four rounds of pairwise register swaps among d0, d1, d2, and d3 using d5 as a temporary, calling a helper routine after each swap.
- `frag_movem_bsr_cmp_beq_subq_addq_bra`: Short code fragment that saves registers on the stack, then calls another routine, then compares d5 with d4, then branches if the last result was zero, then subtracts 1 from d4, then subtracts 1 from d0, then subtracts 1 from d1, then adds 1 to d2, then adds 1 to d3, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_move_swap_adda_addq_dbra_rts`: Short code fragment that saves registers on the stack, then copies a0 to d2, then copies d2 to the memory at an offset from a1, then swaps the halves of d2, then copies d2 to the memory at an offset from a1, then adds d0 to a0, then adds 8 to a1, then loops back while counting down d1, then restores saved registers from the stack, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `frag_ori`: Short code fragment that merges 0 into d5, then merges 0 into d6 (4 times in a row), then merges 0 into d0.
- `setup_render_parameters`: Initializes rendering parameters by calculating coordinate and size values using bit shifts, additions, and rotations, then stores the results in memory locations pointed to by a3.
- `calculate_and_store_coordinates`: Calculates coordinate and size values using bit shifts, additions, and rotations, then stores the results in memory locations pointed to by a5.
- `setup_render_parameters_with_table`: Sets up rendering parameters similar to another routine but uses a table lookup with the d4 register to determine a value stored at a specific memory location, then clears a word at offset 70.
- `setup_render_params`: Initializes rendering parameters by calculating and storing values based on input registers and a lookup table indexed by d4, then updates multiple memory locations with computed coordinates and a table-derived value.
- `setup_render_parameters_with_color`: Sets up rendering parameters by combining color components and storing various coordinate and size values in memory locations pointed to by the a5 register, including setting a fixed value at offset 68.
- `setup_render_parameters_with_color_table`: Sets up rendering parameters similar to another routine but uses a table lookup with the d4 register to determine a color value stored at a specific memory location, then clears a word at offset 70.
- `setup_render_params_2`: Calculates and stores rendering parameters including color values from a table using the d4 register as an index, updates coordinates and pointers, and prepares data for subsequent graphics operations.
- `initialize_graphics_state`: Initializes graphics-related structure entries including a fixed value, pointer assignments, and coordinate updates while preparing for rendering operations, then returns the original register values.
- `configure_render_parameters`: Configures rendering parameters by setting specific memory locations with computed values from a lookup table and updating various structure fields, then clears a word at offset 70.
- `setup_render_fields`: Initializes multiple fields in a data structure with computed values and results from another routine, including updating coordinates and a lookup table index.
- `prepare_render_context`: Initializes render context data by setting up various structure fields with calculated values, performing bit operations, and calling a processing routine.
- `configure_visual_settings`: Sets visual rendering parameters including table lookups, coordinate adjustments, and structure field updates while preparing for graphics operations.
- `update_render_params`: Updates graphics rendering parameters including lookup table indices and coordinate adjustments, then stores results in a data structure.
- `setup_graphics_context`: Initializes graphics context data by copying pointer values, updating coordinate fields, and configuring structure entries with fixed values and computed results.
- `configure_render_target`: Sets up render target parameters including buffer pointers, coordinate updates, and structure field assignments for graphics rendering operations.
- `initialize_display_settings`: Initializes display settings by setting fixed values, updating coordinate fields, and configuring structure entries with computed results from bit operations.
- `setup_render_params_3`: Prepares rendering parameters by combining various input values and storing them at specific offsets within a structure pointed to by a5.
- `process_bitfield_operations`: Processes bitfield operations by shifting and masking input values, then stores intermediate results and performs conditional operations based on the processed data.
- `initialize_graphics_state_2`: Initializes graphics state variables including a large constant value, several word-sized fields, and performs bit manipulation on input registers before storing results.
- `configure_render_settings`: Configures render settings by calculating values based on input coordinates and storing them at specific memory locations within a structure pointed to by a5.
- `frag_btst_bne_rts_3`: Short code fragment that tests bit 6 of the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `frag_cmp_bne_rts`: Short code fragment that compares d2 with d0, then branches if the last result was not zero, then compares d3 with d1, then branches if the last result was not zero, then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine (4 times in a row), then returns.
- `initialize_table_entries`: Initializes a table of entries by setting specific word values at predetermined memory offsets, repeating this operation a fixed number of times.
- `frag_lea_move_bsr`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then loads the address of a location in the code into a2, then copies a location in the code to d2, then calls another routine, then copies a location in the code to d2.
- `update_coordinate_bounds`: Updates coordinate values based on comparisons between input registers and memory contents, storing the results in specified memory locations.
- `frag_lea_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then loads the address of a location in the code into a0, then clears the memory at a0, then loads the address of a location in the code into a0, then clears the memory at a0, then returns.
- `read_joystick_input`: Reads joystick movement data and fire button states, updates global variables with the current input values and performs arithmetic operations on the input differences.
- `perform_arithmetic_operations`: Carries out arithmetic operations including subtraction, negation, bit manipulation, division, multiplication, and addition, storing the final result in a memory location.
- `pack_coordinate_values`: Combines coordinate values from registers into packed 16-bit words and stores them in memory locations, performing bit shifting and masking operations during the process.
- `copy_and_compare_memory_blocks`: Copies a block of memory from one location to another, then compares the copied data with original values.
- `frag_move_movea_bsr_lea_rts`: Short code fragment that copies 3 to d0, then copies 40 to d1, then copies 256 to d2, then copies an address to a0, then calls another routine, then loads the address of a fixed memory address into a0, then copies a fixed memory address to d1, then copies a fixed memory address to d0, then calls another routine, then returns.
- `frag_subi_bra`: Short code fragment that subtracts 37 from d1, then subtracts 71 from d0, then jumps to another point in the code.
- `frag_bsr_lea_move_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then copies a fixed memory address to d1, then copies a fixed memory address to d0, then calls another routine, then returns, then copies 1 to a fixed memory address, then returns.
- `process_data_entries`: Processes data entries by comparing input values against table contents, updating memory locations with calculated results based on index arithmetic.
- `fetch_and_store_values`: Fetches and stores word values from predetermined memory locations using division and multiplication operations to calculate offsets.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_ori_bra`: Short code fragment that merges 0 into d0, then jumps to another point in the code.
- `handle_input_events`: Processes input events from joystick or mouse, updates game state variables based on button presses, and manages frame timing by waiting for vertical blank interrupt.
- `frag_move_lea_clr_dbra_rts_2`: Short code fragment that copies 559 to d0, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_move_rts_3`: Short code fragment that copies 0 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `load_and_sum_bytes`: Loads byte values from memory locations based on calculated offsets, sums these bytes, and stores the result in another memory location.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (3 times in a row), then returns.
- `configure_blitter`: Configures the blitter unit by storing a pointer to a data structure, setting up a hardware register with a specific value, and then calling multiple routines to initialize graphics operations.
- `frag_lea_bsr_rts_3`: Short code fragment that loads the address of a fixed memory address into a3, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a3, then loads the address of a fixed memory address into a0, then calls another routine (2 times in a row), then returns.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `configure_blitter_registers`: Configures multiple blitter registers with specific values and waits for the blitter to finish its current operation before returning.
- `copy_byte_entries`: Copies bytes from a source table to a destination buffer while iterating through the table entries.
- `search_table_entries`: Searches through a table of entries by comparing input values with stored bytes, returning a value from the table when a match is found or when a null terminator is encountered.
- `set_global_pointer`: Sets a global variable to point to another routine and then executes a trap instruction before returning.
- `frag_addi_btst_bne_bsr_addq_rte`: Short code fragment that adds 6 to a fixed memory address, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then calls another routine, then adds 2 to a fixed memory address, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then returns from the exception.
- `frag_movea_move_bra`: Short code fragment that copies an address to a1, then copies an address to a0, then copies an address to d0, then jumps to another point in the code.
- `divide_and_copy_data`: Performs division operations on input values to determine how much data to copy from one location to another.
- `copy_pattern_data`: Copies pattern data from a source buffer to a destination address calculated using division results, handling multiple chunks with specific size constraints and updating pointers accordingly.
- `frag_bsr_movem_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `loop_wait_vbl`: Loops until a vertical blank counter reaches 80, incrementing it each iteration, then calls a graphics update routine.
- `frag_movem_movea_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a0, then copies 2815 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_movea_bset_bclr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies a location in the code to a1, then copies a location in the code to a0, then sets bit 2 of the memory at a4, then calls another routine, then clears bit 2 of the memory at a4, then calls another routine, then restores saved registers from the stack, then returns.
- `update_graphics_pattern`: Updates graphics pattern data by modifying bit flags in a global variable, calling an initialization routine twice with different bit configurations, and adjusting a pointer offset before each call.
- `initialize_hardware`: Configures several hardware registers including DMA control, CIA port B, and performs a bit test loop on CIA port A before returning.
- `frag_move_rts`: Short code fragment that copies 255 to the memory at a4, then copies 247 to the memory at a4, then copies 255 to the memory at a4, then returns.
- `compare_and_branch`: Tests a condition based on the value at a specific memory offset, then branches to different routines depending on whether the test passes or fails.
- `frag_btst_beq_bsr_bra_clr_rts`: Short code fragment that tests bit 4 of the memory at an offset from a4, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then clears the memory at an offset from a6, then returns.
- `frag_move_ori_subi_bra`: Short code fragment that copies d0 to the stack, then copies the memory at a6 to d0, then merges 129 into d0, then subtracts 1 from the memory at an offset from a6, then jumps to another point in the code.
- `bitwise_operations`: Performs bitwise OR and NOT operations on data from a table, stores results to memory, and executes a delay loop before returning.
- `setup_graphics_pattern`: Initializes graphics pattern data by saving registers, storing a pointer to a data structure, calling an initialization routine, and setting up various hardware registers with specific values based on conditional tests.
- `initialize_pattern_data`: Initializes a series of memory locations with predefined bit patterns and performs multiple operations including shifts, copies, and arithmetic calculations to set up data structures for further processing.
- `frag_clr_move_eor_dbra_and_rts`: Short code fragment that clears d4, then copies the memory at a1 (advancing a1) to d6, then exclusive-ors d6 into d4, then loops back while counting down d5, then masks d4 with d1, then returns.
- `frag_move_lsr_bsr`: Short code fragment that copies d4 to the stack, then shifts d4 right by 1, then calls another routine, then copies the top of the stack to d4, then calls another routine.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a1 to d4, then tests bit 0 of the memory at an offset from a1, then branches if the last result was not zero, then tests bit 6 of d4, then branches if the last result was not zero, then sets bit 7 of d4, then jumps to another point in the code.
- `frag_bclr_move_rts`: Short code fragment that clears bit 7 of d4, then copies d4 to the memory at a1, then returns.
- `bit_manipulation`: Executes a series of bit manipulation operations including AND, XOR, shift, and test operations on data in registers and memory locations.
- `memory_configuration`: Configures custom hardware registers related to audio and video settings, performs data validation loops, and updates memory locations with computed values before returning.
- `frag_ori_cmpi_bne_bsr_btst_rts`: Short code fragment that merges 254 into d2, then merges 2 into d2, then compares a fixed memory address with 248, then branches if the last result was not zero, then calls another routine, then tests bit 6 of a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `audio_initialization`: Initializes audio volume registers, sets up data structures in memory, configures CIA registers for input handling, and returns after completing setup operations.
- `mt_end`: Stops the ProTracker music replay by silencing all four audio channels and switching audio DMA off.
- `update_amoeba_strip`: Updates amoeba strip state including position, velocity, and flags, manages DMA configuration based on state, and handles audio register updates for the amoeba strip game mechanics.
- `set_audio_registers`: Stores a specific value and a memory address into a global variable.
- `set_audio_registers_2`: stores a series of specific values into several custom audio registers and sets a global variable.
- `update_amoeba_state`: Processes amoeba state data including position, velocity, and flags, updates global structures, and manages DMA configuration based on state values.
- `update_accumulator`: Updates a signed accumulator by adding or subtracting a scaled value based on flags, clamps the result to a limit, and stores the final value in a table.
- `update_value_with_scaled_offset`: calculates a signed, scaled value using bits from a source pointer and adds it to a target location, then increments a byte in a table.
- `update_position`: Updates a position value based on input data and clamps it within specific bounds, then stores the result in a global structure.
- `frag_bsr_rts_3`: Short code fragment that calls another routine (3 times in a row), then returns.
- `memory_table_setup`: Initializes various memory locations with specific values, sets up table entries for different addresses, configures CIA registers, and returns after completing initialization.
- `input_processing`: Reads input from a hardware register, processes bit rotations, updates lookup tables, performs conditional updates to memory locations, and sets interrupt request flags before returning.
- `update_input_buffer`: Updates an input buffer by shifting bytes and managing a counter, then processes character input based on system state and updates a global variable with the processed character.
- `update_counter_loop`: Processes a countdown loop that decrements a counter and shifts data in a table, then returns.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bne_clr_movem_rts`: Short code fragment that branches if the last result was not zero, then clears d7, then restores saved registers from the stack, then returns.

### Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf bytes 721408-721920 (code never loaded by a reference run)

- `frag_divs_bsr_lea_rts`: Short code fragment that divides d5 by the memory just below a2 (moving a2 down) (signed), then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `compare_string_and_set_flag`: Compares a sequence of characters from memory with the string 'muffbusters' and sets a global flag to 254 if they match, otherwise does nothing.

### Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf bytes 724480-726016 (code never loaded by a reference run)

- `copy_words_and_decode_blitter`: Copies count 16-bit words from the buffer in a0 into a global table at a fixed address using a dbra loop, then tests a global flag and returns if nonzero.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_lsr_bne_move_roxr_addx_dbra_2`: Short code fragment that loads 0 into d0, then shifts d7 right by 1, then branches if the last result was not zero, then copies the memory just below a5 (moving a5 down) to d7, then rotates d7 right through the extend flag by 1, then adds d0 and the extend flag to d0, then loops back while counting down d1, then returns.

### Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 1 of 2).adf bytes 736768-737280 (code never loaded by a reference run)

- `frag_bsr_movem_rts_2`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_clr_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies a location in the code to a0, then copies 2815 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `write_bytes_to_pointer_return`: Writes three bytes in sequence to the address held in a4: first 255, then 247, then 255 again, and returns.
- `frag_btst_beq_bsr_bra`: Short code fragment that tests bit 4 of the memory at an offset from a4, then branches if the last result was zero, then calls frag_move_ori_subi_bra_2, then jumps to another point in the code.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_ori_subi_bra_2`: Short code fragment that copies d0 to the stack, then copies the memory at a6 to d0, then merges 129 into d0, then subtracts 1 from the memory at an offset from a6, then jumps to another point in the code.
- `modify_and_count`: Updates a value in memory, performs bitwise operations on it, stores the result twice, then executes a loop that counts down from a fixed value before returning.

### Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf bytes 721408-721920 (code never loaded by a reference run)

- `verify_signature_sequence`: Calls a string comparison routine multiple times with different memory addresses to verify a signature sequence.
- `compare_string_and_set_flag_2`: Compares a sequence of characters from memory with the string 'muffbusters' and sets a global flag to 254 if they match, otherwise does nothing.

### Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf bytes 724480-726016 (code never loaded by a reference run)

- `copy_words_and_decode_blitter_2`: Copies count 16-bit words from the buffer in a0 into a global table at a fixed address using a dbra loop, then tests a global flag and returns if nonzero.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `shift_and_accumulate`: Loads zero into a register, shifts another register right by one bit, branches if the result is non-zero, copies memory below a pointer to the second register, rotates that register right through the carry flag, adds the carry to the first register, and loops while decrementing a counter.

### Amoeba Strip 69 (1991)(Muffbusters)[cr M12][t +2 Legend](Disk 2 of 2).adf bytes 736768-737280 (code never loaded by a reference run)

- `frag_bsr_movem_rts_3`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_clr_dbra_rts_3`: Short code fragment that saves registers on the stack, then copies a location in the code to a0, then copies 2815 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `write_bytes_to_pointer_return_2`: Stores three consecutive bytes to the address in a4 with values 255, 247, and 255, then returns.
- `frag_btst_beq_bsr_bra_2`: Short code fragment that tests bit 4 of the memory at an offset from a4, then branches if the last result was zero, then calls frag_move_ori_subi_bra_3, then jumps to another point in the code.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_ori_subi_bra_3`: Short code fragment that copies d0 to the stack, then copies the memory at a6 to d0, then merges 129 into d0, then subtracts 1 from the memory at an offset from a6, then jumps to another point in the code.
- `modify_and_count_2`: Updates a value in memory, performs bitwise operations on it, stores the result twice, then executes a loop that counts down from a fixed value before returning.
