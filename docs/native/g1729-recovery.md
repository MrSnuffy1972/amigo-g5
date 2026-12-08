# Game 1729 (vroom (1991)(lankhor)[a]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01729). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (905984 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 17 of 17 units identical (bytes and relocations), 31 raw-word lines |
| Functions named and described | pass, 109 of 109 named (0 author symbols), 109 of 109 described (17 by rule, 58 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1250 of 1250 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 13824 bytes, 11 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2415 of 2415 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 7243 |
| code | 10296 |
| data | 418931 |
| padding | 10 |
| unused | 469504 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Vroom (1991)(Lankhor)[a].adf:bootblock | 1 | 15 | 1 |
| logged disk load from Vroom (1991)(Lankhor)[a].adf boot-block load | 1 | 1003 | 34 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 306 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 369 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 78 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 289 | 17 |
| Vroom (1991)(Lankhor)[a].adf bytes 819200-820224 (code never loaded by a reference run) | 1 | 35 | 1 |
| Vroom (1991)(Lankhor)[a].adf bytes 824832-826368 (code never loaded by a reference run) | 1 | 35 | 1 |
| Vroom (1991)(Lankhor)[a].adf bytes 830976-832000 (code never loaded by a reference run) | 1 | 35 | 1 |
| Vroom (1991)(Lankhor)[a].adf bytes 836608-838144 (code never loaded by a reference run) | 1 | 171 | 1 |
| Vroom (1991)(Lankhor)[a].adf bytes 848384-849408 (code never loaded by a reference run) | 1 | 46 | 1 |
| Vroom (1991)(Lankhor)[a].adf bytes 854016-855552 (code never loaded by a reference run) | 1 | 35 | 1 |
| Vroom (1991)(Lankhor)[a].adf bytes 860160-861184 (code never loaded by a reference run) | 1 | 35 | 1 |
| Vroom (1991)(Lankhor)[a].adf bytes 865792-867328 (code never loaded by a reference run) | 1 | 35 | 1 |
| Vroom (1991)(Lankhor)[a].adf bytes 877568-878592 (code never loaded by a reference run) | 1 | 35 | 1 |
| Vroom (1991)(Lankhor)[a].adf bytes 883200-884736 (code never loaded by a reference run) | 1 | 35 | 1 |
| Vroom (1991)(Lankhor)[a].adf blocks 1602-1603 (bytes 820224-821248) (code never loaded by a reference run, load address unknown) | 1 | 289 | 1 |

## Cases handled

- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: custom-format (non-DOS) disk, 835 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 4 of the 650 PCs the canonical run logged (2423 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- 78 executed addresses below an address (an address) run the game's own code, not harness stubs (their opcode words are not the fake OS's): treated as game code (LOWCODE, 15 Nov 2026)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: the boot block reads 11776 bytes from disk offset 0 to an address (found statically); recovered as a unit
- 3 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-rs-m1500): 78 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 133 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 187 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: bytes 819200-820224 look like code no run loaded: recovered position-independently (load address unknown)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: bytes 824832-826368 look like code no run loaded: recovered position-independently (load address unknown)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: bytes 830976-832000 look like code no run loaded: recovered position-independently (load address unknown)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: bytes 836608-838144 look like code no run loaded: recovered position-independently (load address unknown)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: bytes 848384-849408 look like code no run loaded: recovered position-independently (load address unknown)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: bytes 854016-855552 look like code no run loaded: recovered position-independently (load address unknown)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: bytes 860160-861184 look like code no run loaded: recovered position-independently (load address unknown)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: bytes 865792-867328 look like code no run loaded: recovered position-independently (load address unknown)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: bytes 877568-878592 look like code no run loaded: recovered position-independently (load address unknown)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: bytes 883200-884736 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 call target
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: 11 logged loads cover 24576 bytes of the image
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 880-880 (bytes 450560-451072) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.09)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 913-913 (bytes 467456-467968) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.02)
- Vroom (1991)(Lankhor)[a].adf blocks 1602-1603 (bytes 820224-821248) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 858 of 1024 bytes decode)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 1614-1615 (bytes 826368-827392) outside the filesystem hold data, not code (opcode density 0.037, entropy 5.03)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 1625-1626 (bytes 832000-833024) outside the filesystem hold data, not code (opcode density 0.057, entropy 6.06)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 1637-1638 (bytes 838144-839168) outside the filesystem hold data, not code (opcode density 0.035, entropy 4.51)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 1645-1649 (bytes 842240-844800) outside the filesystem hold data, not code (opcode density 0.052, entropy 5.12)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 1659-1661 (bytes 849408-850944) outside the filesystem hold data, not code (opcode density 0.044, entropy 5.02)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 1671-1672 (bytes 855552-856576) outside the filesystem hold data, not code (opcode density 0.037, entropy 5.25)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 1682-1683 (bytes 861184-862208) outside the filesystem hold data, not code (opcode density 0.059, entropy 6.23)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 1694-1695 (bytes 867328-868352) outside the filesystem hold data, not code (opcode density 0.035, entropy 4.72)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 1702-1702 (bytes 871424-871936) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.12)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 1716-1718 (bytes 878592-880128) outside the filesystem hold data, not code (opcode density 0.044, entropy 5.13)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 1728-1729 (bytes 884736-885760) outside the filesystem hold data, not code (opcode density 0.037, entropy 5.45)
- vroom (1991)(lankhor)[a]/Vroom (1991)(Lankhor)[a].adf: blocks 1737-1737 (bytes 889344-889856) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.12)
- 4 never-loaded region(s), 6144 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 391168 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `step_disk_head_to_track` (Vroom (1991)(Lankhor)[a].adf boot-block load +an address to an address (11776 bytes)): Moves the disk head toward a requested track one step at a time, updating disk control port bits between steps, and then waits for a status bit to clear. Kind: disk hardware/timing check. Pass path: The loop `while (bVar2 != bVar5)` must complete, meaning the head must reach the target track via the specific hardware stepping sequence (sub_0984/sub_097E) without triggering a timeout or error bit in the status register (pbVar7)..
- `process_symbol_table_data` (Vroom (1991)(Lankhor)[a].adf boot-block load +an address to an address (11776 bytes)): Checks bits 4 and 5 of a byte at an offset from a pointer in a0, and if bit 4 is set, calls another routine to modify a bit at a pointer, then enters a loop that compares two values and calls either another routine or a routine that clears a bit at a pointer based on the comparison results. Kind: disk hardware/track check. Pass path: the code following the call (sub_1846) which proceeds to initialize hardware/DMA via an address.
- `frag_ori_move_bclr_beq` (runtime segment an address (play-rs-m1500)): Short code fragment that merges 6 into a fixed memory address, then copies a location in the code to d0, then clears bit 0 of d0, then branches if the last result was zero, then clears bit 2 of a fixed memory address, then copies a location in the code to d1. Kind: disk hardware check. Pass path: branch taken when (uRam0001d92c & 1) == 0, i.e., when the check condition fails and bclr instruction is not executed.
- `initialize_system_state` (runtime segment an address (play-rs-m1500)): Disables interrupts, sets a byte at a memory location, calls two unnamed routines, clears a range of memory using a loop, fills two tables with pointers and zeros using loops, updates two global pointers, and finally copies a string of bytes to a memory location before returning. Kind: disk hardware/drive identification check. Pass path: execution continues to the data loading/copying loop.
- `frag_movem_bclr_bset_move_nop_dbra_rts` (Vroom (1991)(Lankhor)[a].adf bytes 819200-820224 (code never loaded by a reference run)): Short code fragment that saves registers on the stack, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 31 to d1, then copies a fixed memory address to d0, then pauses for one no-operation step, then loops back while counting down d0, then loops back while counting down d1, then restores saved registers from the stack, then returns. Kind: disk track/checksum. Pass path: bra.b an address (first call site) or dbra d0, an address (second call site) - both continue execution after the check passes.
- `toggle_flag_and_delay` (Vroom (1991)(Lankhor)[a].adf bytes 824832-826368 (code never loaded by a reference run)): Clears bit 0 of a global variable, sets bit 0 of the same global variable, then performs two delay loops using values from another global variable and a counter table. Kind: disk hardware check. Pass path: clr.w an address.l.
- `toggle_irq_bit_2` (Vroom (1991)(Lankhor)[a].adf bytes 830976-832000 (code never loaded by a reference run)): Clears bit 0 of a global variable, sets bit 0 of another global variable, and performs two countdown loops using values from global variables. Kind: disk track check. Pass path: branch taken when disk hardware check passes, following bra.b an address instruction.
- `update_port_b` (Vroom (1991)(Lankhor)[a].adf bytes 836608-838144 (code never loaded by a reference run)): Reads a value from a global variable at offset 12 of a structure in a6, writes it to CIAB_PRB, and then reads another value from a global variable at offset 8 of the same structure and writes it to CIAB_PRB. Kind: disk track check. Pass path: bra.b an address (first call site).
- `update_hardware_register` (Vroom (1991)(Lankhor)[a].adf bytes 848384-849408 (code never loaded by a reference run)): Clears and sets a specific bit in a hardware register at address a fixed address, then performs a loop with decrementing counters to access memory locations based on a lookup table. Kind: disk hardware check. Pass path: bra.b an address instruction (unconditional branch) - the routine branches to an address when the hardware check passes, skipping the clr.w an address.l instruction which would clear the hardware register.
- `clear_and_set_bit` (Vroom (1991)(Lankhor)[a].adf bytes 854016-855552 (code never loaded by a reference run)): Clears and sets a specific bit in a hardware register at address a fixed address, then executes two nested loops with decrementing counters to perform repeated operations. Kind: disk track/checksum verification. Pass path: branch taken when disk hardware check passes (clr.w an address.l executed).
- `toggle_hardware_bit` (Vroom (1991)(Lankhor)[a].adf bytes 860160-861184 (code never loaded by a reference run)): Clears and sets a specific bit in a hardware register at address a fixed address, then executes two nested loops with decrementing counters to perform repeated operations. Kind: disk hardware check. Pass path: bra.b an address (branch taken when check passes).
- `toggle_irq_bit` (Vroom (1991)(Lankhor)[a].adf bytes 865792-867328 (code never loaded by a reference run)): Clears bit 0 of a global variable, sets bit 0 of another global variable, and then performs two countdown loops using values from global memory locations before returning. Kind: disk track check. Pass path: branch taken when disk hardware check passes, following bra.b an address instruction.
- `toggle_flag_bit` (Vroom (1991)(Lankhor)[a].adf bytes 877568-878592 (code never loaded by a reference run)): Clears bit 0 of a global variable, sets bit 0 of another global variable, and performs two counted loops using values from global variables. Kind: disk hardware check. Pass path: bra.b an address (first call site).
- `toggle_interrupt_flag` (Vroom (1991)(Lankhor)[a].adf bytes 883200-884736 (code never loaded by a reference run)): Reads a global variable, clears bit 0 of another global variable, sets bit 0 of the same global variable, and performs two counted loops before returning. Kind: disk track check. Pass path: branch taken when disk hardware check passes, following bra.b an address instruction.

## Functions


### Vroom (1991)(Lankhor)[a].adf:bootblock

- `read_boot_track_then_halt`: Repeatedly issues a read request through the exec library's synchronous I/O call until the request's status byte clears, then issues a second device command.

### logged disk load from Vroom (1991)(Lankhor)[a].adf boot-block load

- `disable_all_interrupts_and_dma`: Writes the value that clears every enable bit (bit 15 clear, the rest set) to the interrupt and DMA control registers three times, calls one unnamed routine, and then loops forever.
- `manage_interrupt_enable_bits`: The decompiler produced no pseudo-code, so this follows only the listed facts: the routine touches the interrupt enable and interrupt request registers, makes two unnamed calls, and is called from one unnamed routine.
- `patch_and_copy_timer_code`: Programs timer registers of the CIA chip, copies a block of routine code into RAM, and writes a series of instruction words, among them no-op and return-from-subroutine words, into that memory.
- `clear_interrupt_and_dma_enables`: Clears a status variable, calls one unnamed routine, clears the variable again, writes the value that clears all enable bits to the interrupt and DMA control registers, and returns.
- `call_then_set_status_negative`: Calls one unnamed routine, then sets the status variable to all ones and returns the register pair unchanged.
- `unpack_literals_and_back_copies`: Decodes a packed stream with a bit reader, either copying a run of bytes from earlier output or emitting a literal byte.
- `step_disk_head_to_track`: Moves the disk head toward a requested track one step at a time, updating disk control port bits between steps, and then waits for a status bit to clear.
- `select_side_and_step_head`: Stores a value into a buffer, sets or clears a control bit according to its low bit, steps the head toward a target one track at a time, and waits for a status bit to clear.
- `seek_head_by_byte_steps`: Calls a routine that returns a current value, steps toward a target byte one unit at a time until they match, and then waits for a status bit to clear.
- `wait_until_status_bit_clear`: Loops while the busy flag in the byte at the address register stays set, then returns.
- `set_control_bit_then_halt`: Clears the two low bits of the byte at the address register, sets bit 0, and then loops forever without returning.
- `set_bit_pair_then_halt`: Sets bit 1, clears bit 0 and sets bit 0 of the byte at the address register, then loops forever without returning.
- `frag_lea_bsr_movea_rts`: Short code fragment that loads the address of the memory at an offset from a3 into a4, then calls another routine, then copies a4 to a3, then returns.
- `process_bit_pairs`: Processes two 32-bit values from memory locations pointed to by a4 and a3, performs bitwise AND operations with d2, then XORs the results together and stores the final value in d4.
- `decompress_bitstream_data`: Reads a bitstream to perform a run-length or literal-based decompression, writing decoded values to a destination buffer pointed to by a register.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `copy_block_to_low_memory`: Calls one unnamed routine, then copies a fixed block of 23 longwords from one address to a fixed low-memory address.
- `poll_timer_flag_with_timeout`: Sets a countdown to nine and polls a status bit until it is set or the count runs out, then leaves the status variable at a fixed value.
- `strobe_port_and_read_word`: Sets a control byte on the port, calls routines to read a value, and returns either a fixed flag or the high word of the register, depending on an input bit.
- `set_port_control_bits`: Sets the high bits of the port control byte to a fixed mask while keeping a middle group of bits, then returns.
- `process_symbol_table_data`: Checks bits 4 and 5 of a byte at an offset from a pointer in a0, and if bit 4 is set, calls another routine to modify a bit at a pointer, then enters a loop that compares two values and calls either another routine or a routine that clears a bit at a pointer based on the comparison results.
- `frag_bclr_bra`: Short code fragment that clears bit 1 of the memory at a0, then jumps to another point in the code.
- `modify_bit_status`: Sets bit 0 of a byte at the address in a0, saves registers to the stack, clears bit 0 and sets bit 0 of the same byte, then loads a pointer into a1 from a hardware register.
- `write_disk_dma_length`: The decompiler produced no pseudo-code, so this follows only the listed facts: the routine writes the disk length register, makes seven unnamed calls, and is called from two unnamed routines.
- `read_signed_disk_blocks`: Reads disk blocks, comparing each header word with a fixed signature, and decodes each matching payload into memory with a marker-based run decoder until the byte count runs out.
- `find_block_and_copy_longs`: Searches a word table for a key, and on a match with a checked byte copies a 128-longword block into the record at that position.
- `call_routine_and_return`: Calls one unnamed routine and returns with whatever it left in the registers.
- `merge_odd_even_mfm_bits`: Combines a value with two longwords from memory by masking one of them and shifting another left by one bit, the way the odd and even bit streams of MFM data are merged.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `decompress_bitstream_data_2`: Reads data from disk into a buffer and performs bitwise decompression by extracting bits from a stream to reconstruct bytes.
- `update_global_pointers`: Clears two global longwords, copies two words from a table into two global locations, and then performs a loop that adds values from the table to a pointer before storing the result in a global longword and returning.
- `decode_compressed_data_stream`: Decodes a compressed data stream using a symbol table and bit-shifting operations, writing the resulting bytes to a destination buffer.
- `store_state_and_refresh`: Stores three incoming register values into a status area; if the first value differs from the stored one, it saves it and calls an unnamed routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_data_and_dispatch_subroutines`: Copies twenty-two 32-bit words from a source table to a destination table using a loop, updates several global variables and a specific memory location, calls a sequence of subroutines while updating that memory location with various values, and finally checks hardware registers to decide whether to call another routine or return.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `search_and_process_table`: Searches a memory range for a specific pattern of words, then copies a block of data and processes a table by extracting the top two bits of each word to store as a byte, while also calculating a complementary value for a secondary destination.
- `copy_data_and_process_table`: Copies 751 words from one memory location to another, then processes a table by extracting the top 2 bits from each word to store a byte in a destination table and a complementary byte in a secondary table.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (asr.b) and then falls through into the code that follows, with no return of its own.
- `configure_hardware_and_interrupts`: Sets several global pointers, configures hardware registers for display and DMA, populates a table with four 32-bit values, clears sixteen bytes starting at a hardware register through a loop, updates two global variables using the contents of a hardware register, stores six addresses into a table, and modifies the interrupt enable register.
- `copy_and_modify_data`: Copies 207 words from one memory location to another using a loop, stores the resulting pointer in a global variable, and then copies 119 bytes from a second location to the destination while incrementing the destination byte by 7 for each byte copied, finally storing that pointer in another global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_interrupt`: Checks bit 4 and bit 3 of the interrupt status register, and if both are set, jumps to an address stored at an offset of 8 from a pointer loaded from a global variable, then returns from interrupt.
- `dispatch_interrupt_request_bits`: Checks the interrupt enable and request registers to test the master enable bit and specific request bits.
- `dispatch_interrupt_handler`: Tests bit 7 of a value from a hardware register and, if clear, writes 128 to a hardware register, loads a pointer from offset 24 of a0 into a0, and jumps to that address.
- `jump_via_pointer_if_bit_set_alt`: Tests bit 3 of d0 and, if clear, writes 256 to a hardware register, loads a pointer from offset 28 of a0 into a0, and jumps to that address.
- `jump_via_pointer_if_bit_set`: Tests bit 3 of d0 and, if clear, writes 512 to a hardware register, loads a pointer from offset 24 of a0 into a0, and jumps to that address.
- `jump_via_pointer`: Tests bit 3 of d0 and, if clear, writes 1024 to a hardware register, loads a pointer from offset 24 of a0 into a0, and jumps to the address in a0; otherwise it returns immediately.
- `restore_registers_and_return`: Restores d0 and a0 from the stack and returns from a subroutine.
- `handle_exception_interrupt`: Saves d0 and a0 to the stack, loads a value from a memory location, checks bits 7 and 6 of that value, and if both are clear, writes a value to a hardware register and jumps to a location stored in a table.
- `frag_movem_rte`: Short code fragment that restores saved registers from the stack, then returns from the exception.
- `modify_registers_and_return_from`: Subtracts a word from a pointer in a2, performs several bitwise OR operations on d0, restores d0 and a0 from the stack, and returns from an exception.
- `read_cia_and_return`: Reads a byte from a CIA register into d0, restores d0 and a0 from the stack, and returns from a subroutine.
- `handle_keyboard_input`: Reads a byte from the keyboard serial register, performs bitwise transformations, updates a global variable, and conditionally writes specific bytes to a table at offset a8a0, or increments/decrements two different global counters based on the input value, before returning via an exception return.
- `frag_or_move_rts`: Short code fragment that merges the memory at a4 (advancing a4) into d1, then copies 8 to a fixed memory address, then returns.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_rts`: Short code fragment that copies 4 to a fixed memory address, then returns.
- `run_indexed_handler_once`: Tests a signed index and, when it is non-negative, stores a table entry, sets the index to a sentinel and calls through the entry; otherwise it calls one unnamed routine and clears the index.
- `dispatch_indexed_routine`: Loads a word from a memory location using a signed index in d0, and if the index is non-negative, writes 65535 to a memory location, loads a pointer from a table using d0, and jumps to an address found at offset 12 of that table entry.
- `call_routine_and_clear_index`: When a signed index is non-negative, calls one unnamed routine and then sets the index to minus one; otherwise it returns without doing anything.
- `update_stepped_table_2`: Checks a global variable, increments it by 2 if it is not negative, and if it is not negative, it loads a value from a table, sets a global variable to a longword of all ones, and calls a routine via a pointer from that table.
- `update_stepped_table`: If a global variable is not negative, it calls another routine to write a stepped longword table, sets a global variable to negative one, and then copies 15 words from a table starting at a pointer in a0 to a destination starting at a pointer in a1.
- `write_stepped_longword_table`: Writes a sequence of longword entries to a buffer, each holding a running value that increases by a fixed step and split into two 16-bit words.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `start_copper_list_2`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `start_copper_list_3`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `set_display_fetch_registers`: Writes the bitplane control register and the display data fetch start and stop registers with fixed values.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 41472 to the memory at an offset from a0, then copies 60 to the memory at an offset from a0, then copies 212 to the memory at an offset from a0, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `read_joystick_and_mouse_ports`: Reads the joystick and mouse port registers JOY0DAT and JOY1DAT, the CIA port registers and POTGOR, and updates a small counter tracking the fire and right and middle buttons.
- `initialize_table_pointers`: Saves registers to the stack, stores the address 35414 into two global variables, copies a word from the address in a0 to a destination at a calculated offset, and performs a bitwise AND on a value in d2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_global_values`: Stores the longword value 7c174 into two different global variables and clears a third global variable before returning.
- `store_longword_values`: Stores the longword value 3458 into two different global variables before returning.
- `update_global_and_call`: Compares a register to a global variable, updates that global if they differ, and then calls another routine multiple times.
- `increment_global_in_loop`: Sets a global variable to the value in a1, then if a register is not 11, it calls another routine; otherwise it enters a loop that calls another routine 8 times while adding 15532 to a global variable and incrementing a counter.
- `set_port_value`: Calls another routine and then writes 65535 to a port at offset 58.
- `call_other_routine`: Calls another routine and returns.
- `call_routine_and_set_global_flag`: Calls another routine and then stores 65535 into a global variable before returning.
- `execute_nested_loops`: loads a value from a global variable into d0 and a constant into d1, then executes nested loops that decrement these values until they reach negative one.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_ori_move_bclr_beq`: Short code fragment that merges 6 into a fixed memory address, then copies a location in the code to d0, then clears bit 0 of d0, then branches if the last result was zero, then clears bit 2 of a fixed memory address, then copies a location in the code to d1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_address_and_trap`: Saves registers d1-d7 and a0-a6, computes its own return address and stores it into a global variable, then executes trap zero to enter the operating system.
- `initialize_system_state`: Disables interrupts, sets a byte at a memory location, calls two unnamed routines, clears a range of memory using a loop, fills two tables with pointers and zeros using loops, updates two global pointers, and finally copies a string of bytes to a memory location before returning.
- `copy_structure_members`: Calls two routines, loads three words from a structure in a6 into d0, calls a third routine twice, and then stores two longwords from a table into the memory locations pointed to by a0.
- `set_values_to_max`: Stores a maximum signed word value into three consecutive word-sized locations relative to a pointer.
- `initialize_memory_values`: Calls two routines, then stores three maximum signed word values from a table into consecutive locations relative to a structure, copies two longwords into global variables, and clears a word at a fixed offset.
- `set_bit_and_store`: Sets bit 15 of register d0 and stores the resulting word at the pointer in a0, then increments a0.
- `wait_for_byte_zero`: Enters a loop that continues as long as the byte at offset 6 of the structure in a6 is non-zero.
- `modify_d0_via_memory`: Performs several bitwise OR operations on register d0, including one that reads a byte from the pointer in a0 into d0.
- `clear_data_register_zero`: Performs a logical OR operation on data register zero with zero.
- `write_space_to_memory`: Writes a space character to a memory location relative to a global pointer.
- `check_hardware_and_set_value`: Checks certain bits in a hardware register and, if a condition is met, writes a value to a memory location relative to a pointer.
- `modify_byte_and_loop`: Performs bitwise operations on a byte in memory, updates a global variable based on another memory value, and executes a fixed-count loop.
- `find_string_null_terminator`: Searches through a string in memory until a null terminator or a specific condition is met, potentially calling another routine during the process.
- `copy_string_to_memory`: Compares a byte from a pointer in a1 against a table to find a match, then copies 7 blocks of 80 bytes from a source table to a destination buffer in a0 using an increment of 80.
- `update_string_and_format_numbers`: Updates a counter in a global variable based on a value in a table, performing bitwise operations and conditional increments, then iterates through a table to convert numeric values into ASCII digit strings stored in a global buffer and calls another routine for each character.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `tiny_ori_2`: Small routine of 1 instruction that merges 230 into d5.

### Vroom (1991)(Lankhor)[a].adf bytes 819200-820224 (code never loaded by a reference run)

- `frag_movem_bclr_bset_move_nop_dbra_rts`: Short code fragment that saves registers on the stack, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 31 to d1, then copies a fixed memory address to d0, then pauses for one no-operation step, then loops back while counting down d0, then loops back while counting down d1, then restores saved registers from the stack, then returns.

### Vroom (1991)(Lankhor)[a].adf bytes 824832-826368 (code never loaded by a reference run)

- `toggle_flag_and_delay`: Clears bit 0 of a global variable, sets bit 0 of the same global variable, then performs two delay loops using values from another global variable and a counter table.

### Vroom (1991)(Lankhor)[a].adf bytes 830976-832000 (code never loaded by a reference run)

- `toggle_irq_bit_2`: Clears bit 0 of a global variable, sets bit 0 of another global variable, and performs two countdown loops using values from global variables.

### Vroom (1991)(Lankhor)[a].adf bytes 836608-838144 (code never loaded by a reference run)

- `update_port_b`: Reads a value from a global variable at offset 12 of a structure in a6, writes it to CIAB_PRB, and then reads another value from a global variable at offset 8 of the same structure and writes it to CIAB_PRB.

### Vroom (1991)(Lankhor)[a].adf bytes 848384-849408 (code never loaded by a reference run)

- `update_hardware_register`: Clears and sets a specific bit in a hardware register at address a fixed address, then performs a loop with decrementing counters to access memory locations based on a lookup table.

### Vroom (1991)(Lankhor)[a].adf bytes 854016-855552 (code never loaded by a reference run)

- `clear_and_set_bit`: Clears and sets a specific bit in a hardware register at address a fixed address, then executes two nested loops with decrementing counters to perform repeated operations.

### Vroom (1991)(Lankhor)[a].adf bytes 860160-861184 (code never loaded by a reference run)

- `toggle_hardware_bit`: Clears and sets a specific bit in a hardware register at address a fixed address, then executes two nested loops with decrementing counters to perform repeated operations.

### Vroom (1991)(Lankhor)[a].adf bytes 865792-867328 (code never loaded by a reference run)

- `toggle_irq_bit`: Clears bit 0 of a global variable, sets bit 0 of another global variable, and then performs two countdown loops using values from global memory locations before returning.

### Vroom (1991)(Lankhor)[a].adf bytes 877568-878592 (code never loaded by a reference run)

- `toggle_flag_bit`: Clears bit 0 of a global variable, sets bit 0 of another global variable, and performs two counted loops using values from global variables.

### Vroom (1991)(Lankhor)[a].adf bytes 883200-884736 (code never loaded by a reference run)

- `toggle_interrupt_flag`: Reads a global variable, clears bit 0 of another global variable, sets bit 0 of the same global variable, and performs two counted loops before returning.

### Vroom (1991)(Lankhor)[a].adf blocks 1602-1603 (bytes 820224-821248) (code never loaded by a reference run, load address unknown)

- `undefined_routine`: The routine contains data that does not decode as valid instructions and therefore performs no discernible operations.
