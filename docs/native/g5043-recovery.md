# Game 5043 (Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05043). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 23 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 11 of 11 named (0 author symbols), 11 of 11 described (4 by rule, 3 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 83 of 83 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 271481 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 467 of 467 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 18080 |
| code | 1252 |
| data | 590501 |
| padding | 6103 |
| unused | 285184 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf:prompt | 2 | 117 | 2 |
| Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf:POLICEQUEST | 3 | 223 | 6 |
| Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf:Type | 2 | 117 | 2 |
| Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf:bootblock | 1 | 10 | 1 |
| vol.1 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file]/Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf: file Data/vol.2 (header 161314 bytes, blocks hold 113216): its blocks are judged as raw blocks outside the filesystem
- Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file]/Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf:Data/vol.0: high-entropy data file (7.82 bits/byte), classified as packed data
- Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file]/Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf:Data/vol.1: high-entropy data file (7.82 bits/byte), classified as packed data
- extended reference run ignored: it does not re-execute 35 of the 83 PCs the canonical run logged (131301 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 131180 of its 131301 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 15 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 15 PCs the canonical run never executed (not a prefix of it)
- Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file]/Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf:POLICEQUEST: TNM Cruncher 1.1 (xfd) stream found by ancient scan (69032 -> 99752 bytes) but only 0 of 47 sampled windows are in reference RAM: not used
- Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file]/Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf:Data/vol.1: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file]/Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf: blocks 897-897 (bytes 459264-459776) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.83)
- 1 never-loaded region(s), 271481 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 164352 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf:prompt

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf:POLICEQUEST

- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `unpack_resource_table_entries`: Reads a packed stream via a helper routine, allocates memory for an array of eight-byte descriptors using Exec AllocMem with clear-on-fail, then iterates over each descriptor dispatching on hunk type codes (999–1004) to either copy data into allocated buffers, skip entries, or adjust pointer offsets within the table.
- `copy_linked_list_entries`: If a global flag in d5 is nonzero, increments a global counter in d6, sets the flag to one, and returns.
- `unpack_stream_with_pointer_shift`: Decompresses a packed stream like its neighbour, reading bits through a shift routine that takes a 32-bit value from the four bytes before the source pointer, shifts it right and sets its top bit.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_bitstream_store_pointer`: Repeats a shift of the bit buffer right by one place for a count in D1, storing the current pointer's low word into a global on each pass.

### Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf:Type

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found at a field indexed by each entry's count.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Police Quest - In Pursuit of the Death Angel v2.0b (1989-02-22)(Sierra)[h Darkness][b corrupt file].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
