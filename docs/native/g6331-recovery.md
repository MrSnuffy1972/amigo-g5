# Game 6331 (mega motion (1993)(black legend)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06331). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903184 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 28 of 28 named (0 author symbols), 28 of 28 described (9 by rule, 15 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 247 of 247 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 569 of 569 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 3310 |
| data | 824610 |
| unused | 75264 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Mega Motion (1993)(Black Legend).adf:bootblock | 1 | 63 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 287 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 205 | 9 |

## Cases handled

- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: custom-format (non-DOS) disk, 1611 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 127 of the 254 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f150 ignored: it logged 121167 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121167 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-lgpwide): 100 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 86 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (44 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (44 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: 2 track-loaded blocks found in recovered runtime segments and classified through them
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: blocks 2-11 (bytes 1024-6144) outside the filesystem hold data, not code (opcode density 0.010, entropy 4.57)
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: blocks 13-49 (bytes 6656-25600) outside the filesystem hold data, not code (opcode density 0.006, entropy 5.07)
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: blocks 179-279 (bytes 91648-143360) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.14)
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: blocks 290-389 (bytes 148480-199680) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.14)
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: blocks 602-604 (bytes 308224-309760) outside the filesystem hold data, not code (opcode density 0.057, entropy 4.08)
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: blocks 630-630 (bytes 322560-323072) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: blocks 643-647 (bytes 329216-331776) outside the filesystem hold data, not code (opcode density 0.023, entropy 2.42)
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: blocks 649-686 (bytes 332288-351744) outside the filesystem hold data, not code (opcode density 0.044, entropy 2.46)
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: blocks 693-704 (bytes 354816-360960) outside the filesystem hold data, not code (opcode density 0.018, entropy 3.89)
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: blocks 706-970 (bytes 361472-497152) outside the filesystem hold data, not code (opcode density 0.009, entropy 7.12)
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: blocks 990-1298 (bytes 506880-665088) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.56)
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: blocks 1300-1310 (bytes 665600-671232) outside the filesystem hold data, not code (opcode density 0.023, entropy 7.08)
- mega motion (1993)(black legend)/Mega Motion (1993)(Black Legend).adf: blocks 1720-1759 (bytes 880640-901120) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.35)
- 5 packed track region(s), 346624 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Mega Motion (1993)(Black Legend).adf:bootblock

- `initialize_coprocessor_and_i_o_request`: Allocates a memory block via the system library, fills it with three long values (a COP1 instruction pattern, a size constant, and an end marker), writes its address to the COP1 jump register, then calls another routine seventeen times with descending color-mask values from a fixed address down to a fixed address.
- `frag_move_cmp_beq_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `open_library_install_cop1_handler`: Opens a library with version 39, and if successful closes it via offset -888 of the library structure after calling a subroutine with a string pointer in a5.
- `loop_trap_calls_until_negative`: Loops by making two sets of system calls via trap instructions (function 1300 then function 135), storing a 16-bit result into a global variable and writing to the COP1LCH hardware register each iteration.
- `process_wide_sprite_command_stream`: Reads commands from a stream pointed to by a4, dispatching on three command codes: one allocates multiple memory blocks via AllocMem (MEMF_CHIP / MEMF_CLEAR) and stores their pointers in a linked list with size headers, while the other two copy longword data into a current block's payload area.
- `store_handler_pointers_globally`: Loads five code addresses via PC-relative lea instructions and stores them sequentially into global variables at offsets 128, 132, 136, 140, and 144, effectively populating a table of handler function pointers.
- `frag_move_lea_bsr_rte`: Short code fragment that copies 20131 to a fixed memory address (5 times in a row), then loads the address of a location in the code into a5, then calls another routine (2 times in a row), then returns from the exception.
- `frag_bsr_move_rte`: Short code fragment that calls another routine, then copies a location in the code to a fixed memory address (2 times in a row), then returns from the exception.
- `frag_bsr_rte`: Short code fragment that calls another routine, then returns from the exception.
- `frag_lea_move_rte`: Short code fragment that loads the address of a location in the code into a0, then copies 1 to the memory at a0, then returns from the exception.
- `allocate_and_initialize_buffer`: Saves registers d1-d7 and a0-a6, computes a size as (d1 + 1) multiplied by 512 plus 4, calls exec.AllocMem with MEMF_CLEAR flag (a fixed address), stores the returned pointer at offset 8 of the structure in a5, then calls three sub-routines to initialize the allocated buffer before restoring registers and returning.
- `free_and_allocate_wide_data`: Saves registers d1-d7 and a1-a6, calls a sub-routine to process data from a global pointer in a4, then frees previously allocated memory via exec.FreeMem using pointers from two global variables.
- `free_memory_block_chain`: Iterates through a linked list of memory blocks by shifting an index left by 2 to form an address, reading the next-block pointer from each node, and calling exec.FreeMem on it.
- `toggle_ciab_portb_bit3`: Reads the CIAB Port B register at hardware address a fixed address, sets bits 0, 3, and 7 by OR-ing with 137, writes the result back, then XOR-s with bit 3 to toggle that bit and writes the final value.
- `frag_movem_addi_move_lsr_bsr_rts`: Short code fragment that saves registers on the stack, then adds 4 to d0, then copies d0 to d1, then shifts d1 right by 2, then calls another routine, then restores saved registers from the stack, then returns, then restores saved registers from the stack (2 times in a row), then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a5, then loads the address of a fixed memory address into a6, then copies a fixed memory address to the memory at an offset from a5 (2 times in a row), then copies the memory at an offset from a6 to the memory at an offset from a5 (2 times in a row), then copies 16347 to the memory at an offset from a6, then returns.
- `initialize_audio_interrupt_registers`: Sets bit 7 of CIAB Port B, then writes 16351 to the custom chip INTENA register to configure interrupt masking.
- `configure_dma_and_cia_registers`: Writes to the custom chip DMACON and INTENA registers to configure DMA channels and interrupt enables, and accesses CIAA Port A which holds joystick/mouse fire button and disk status data.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `contains_no_op_data_words`: Consists of fourteen identical ori.b #0,d0 instructions that each modify nothing, indicating this range is a data table rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `configure_blitter_display_registers`: Clears a status byte pointed to by a5, optionally waits for a fire button via CIAA_PRA bit 4, then reads a word at offset 8 of the structure in a3 and sets display-control bits accordingly.
- `validate_and_load_sprite_table`: Selects one of two 32-bit magic patterns based on whether a value at offset 18 of the structure in a3 is below 1760, writes it to hardware registers via a6 and to a buffer pointed to by offset 12 of a3, then iterates up to 10 entries from that buffer validating each entry's packed coordinates against expected values before storing valid sprite indices and pointers into a table at offset 20 of the structure in a3.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `handle_trap_exception_flags`: Tests bit 1 of a 16-bit word at offset 30 of the structure in a6; if set, stores 1 at offset 4 of the structure in a3 and 2 at offset 156 of the structure in a6, then returns from exception.
- `frag_move_bra`: Short code fragment that copies 2 to d0, then jumps to another point in the code.
- `frag_move_dbra_rts`: Short code fragment that copies 1000 to d0, then loops back while counting down d0, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_movem_move_subi_bne_dbra_rts`: Short code fragment that saves registers on the stack, then copies 1000 to d2, then subtracts 1 from d2, then branches if the last result was not zero, then loops back while counting down d0, then restores saved registers from the stack, then returns.
