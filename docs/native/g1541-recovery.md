# Game 1541 (golden axe (1990)(virgin)[cr angels - genesis - defjam][t +2 angels]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01541). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (905440 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 55 of 55 named (0 author symbols), 55 of 55 described (11 by rule, 12 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 100 of 100 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 501 of 501 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2634 |
| code | 1606 |
| data | 896592 |
| unused | 4608 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Golden Axe (1990)(Virgin)[cr Angels - Genesis - Defjam][t +2 Angels].adf:bootblock | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 393 | 40 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 102 | 14 |

## Cases handled

- golden axe (1990)(virgin)[cr angels - genesis - defjam][t +2 angels]/Golden Axe (1990)(Virgin)[cr Angels - Genesis - Defjam][t +2 Angels].adf: custom-format (non-DOS) disk, 1749 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 74 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 26 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- golden axe (1990)(virgin)[cr angels - genesis - defjam][t +2 angels]/Golden Axe (1990)(Virgin)[cr Angels - Genesis - Defjam][t +2 Angels].adf: 1 track-loaded blocks found in recovered runtime segments and classified through them
- golden axe (1990)(virgin)[cr angels - genesis - defjam][t +2 angels]/Golden Axe (1990)(Virgin)[cr Angels - Genesis - Defjam][t +2 Angels].adf: blocks 2-10 (bytes 1024-5632) hold ASCII text
- golden axe (1990)(virgin)[cr angels - genesis - defjam][t +2 angels]/Golden Axe (1990)(Virgin)[cr Angels - Genesis - Defjam][t +2 Angels].adf: blocks 13-25 (bytes 6656-13312) outside the filesystem hold data, not code (opcode density 0.009, entropy 4.23)
- golden axe (1990)(virgin)[cr angels - genesis - defjam][t +2 angels]/Golden Axe (1990)(Virgin)[cr Angels - Genesis - Defjam][t +2 Angels].adf: blocks 28-1742 (bytes 14336-892416) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.07)
- 1 packed track region(s), 5632 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `write_constant_then_return_zero` (runtime segment an address): Stores a fixed constant into a control byte, calls a subroutine and returns zero. Kind: checksum trap / integrity check. Pass path: return 0.
- `bit_bang_pulses_while_flagged` (runtime segment an address): While a flag bit in a global byte is set, it sets a bit in a control byte, calls a subroutine, and waits until a second flag bit clears. Kind: disk hardware timing/sync check. Pass path: the loop terminates and execution continues to the instruction following the call (clr.b (a2)).
- `alternate_control_bit_by_value` (runtime segment an address): Stores the input byte into a memory location and branches on its lowest bit. Kind: disk hardware/sync check. Pass path: the branch where (in_D0b & 1) != 0 (the 'else' path).
- `clear_control_bit_then_call` (runtime segment an address): Clears bit two of a control byte and calls a subroutine. Kind: control bit check/trap. Pass path: u1__sub_083C() continues execution normally.
- `pulse_control_bit_and_wait` (runtime segment an address): Clears and then sets the lowest bit of a control byte, calls a subroutine, and waits until a flag bit in a global byte is clear. Kind: disk hardware timing/sync check. Pass path: the loop terminates when bit 5 of an address is cleared, allowing execution to proceed to the next instruction.
- `emit_signed_step_pulses` (runtime segment an address): Compares a stored byte with a new value and sets a direction bit on a control byte to match the sign of the difference. Kind: disk hardware timing/pulse check. Pass path: the code following the call site (bsr.w an address, bsr.w an address, nop).
- `emit_step_pulses_from_registers` (runtime segment an address): Compares two register values after halving them and sets a direction bit on a control byte to match the sign of the difference. Kind: disk hardware timing/pulse control. Pass path: the routine executes the loop to emit the required number of pulses/cycles to synchronize the disk head or motor timing.
- `emit_pulses_with_clear_direction` (runtime segment an address): Clears bit one of a control byte, then calls a subroutine once per unit of a count register. Kind: disk hardware timing/pulse check. Pass path: the code following the loop/subroutine completion.
- `write_fixed_control_then_call` (runtime segment an address): Writes a fixed control value to a port register and calls a subroutine; nothing else is done. Kind: checksum or integrity trap. Pass path: the instruction immediately following the call (the nop sequence).
- `retry_bit_pulse_until_ready` (runtime segment an address): Clears and sets a bit in a control byte around a series of subroutine calls, repeating while a subroutine reports a nonzero result. Kind: disk hardware/timing check. Pass path: the loop continues to u1__sub_09E2 and u1__sub_0A6C, eventually returning when unaff_A5 <= extraout_A0.

## Functions


### Golden Axe (1990)(Virgin)[cr Angels - Genesis - Defjam][t +2 Angels].adf:bootblock

- `copy_boot_data_low_memory`: Copies one kilobyte of boot data into low memory at a fixed destination, one longword at a time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `build_bit_reversed_byte_table`: Fills a 256-entry table in reverse order with the bit-reversed form of each byte value, shifting one bit at a time for eight steps per entry.
- `load_immediate_and_branch`: Loads a 32-bit immediate value into register d0 and performs a short branch.
- `run_init_steps_entry_zero`: Runs four subroutines in sequence, then calls another subroutine only when a flag byte in table entry zero is nonzero.
- `run_init_steps_for_index`: Runs four subroutines in sequence, then calls another subroutine when a flag byte in a table, indexed by an input register, is nonzero.
- `write_constant_then_return_zero`: Stores a fixed constant into a control byte, calls a subroutine and returns zero.
- `tiny_nop_rts`: Small routine of 2 instructions that does nothing for one instruction, then returns.
- `call_subroutine_return_zero`: Calls one subroutine and returns zero.
- `write_three_bytes_then_wait`: Writes three constants to a control location in turn, then polls a status byte until its lowest bit is set.
- `program_cia_timer_and_wait`: Writes three values to the CIA B timer control and timer count registers, then polls the interrupt control status until its lowest bit is set.
- `bit_bang_pulses_while_flagged`: While a flag bit in a global byte is set, it sets a bit in a control byte, calls a subroutine, and waits until a second flag bit clears.
- `tiny_clr_rts`: Small routine of 2 instructions that clears (a2), then returns.
- `alternate_control_bit_by_parity`: Increments a counter byte and branches on its parity.
- `alternate_control_bit_by_value`: Stores the input byte into a memory location and branches on its lowest bit.
- `clear_control_bit_then_call`: Clears bit two of a control byte and calls a subroutine.
- `pulse_control_bit_and_wait`: Clears and then sets the lowest bit of a control byte, calls a subroutine, and waits until a flag bit in a global byte is clear.
- `emit_signed_step_pulses`: Compares a stored byte with a new value and sets a direction bit on a control byte to match the sign of the difference.
- `emit_step_pulses_from_registers`: Compares two register values after halving them and sets a direction bit on a control byte to match the sign of the difference.
- `emit_pulses_with_clear_direction`: Clears bit one of a control byte, then calls a subroutine once per unit of a count register.
- `emit_pulses_with_set_direction`: Sets bit one of a control byte, then calls a subroutine once per unit of a negated count register.
- `write_fixed_control_then_call`: Writes a fixed control value to a port register and calls a subroutine; nothing else is done.
- `retry_bit_toggle_until_done`: Repeatedly checks two conditions by calling a subroutine, and while either returns nonzero it clears and sets a bit in a control byte through a series of further calls.
- `stub_two_instruction_call`: A two-instruction routine that makes one call.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `retry_bit_pulse_until_ready`: Clears and sets a bit in a control byte around a series of subroutine calls, repeating while a subroutine reports a nonzero result.
- `wait_for_disk_sync_word`: Sets up the disk controller for reading with the standard MFM sync pattern, then waits for the sync interrupt flag with a timeout.
- `start_disk_read_with_sync`: Points the disk DMA address at a buffer, sets the disk sync and DMA control registers, then waits for the sync interrupt flag with a timeout.
- `retry_disk_sync_until_match`: Repeatedly sets the disk sync and DMA registers and waits for the sync flag, checking the data for the standard MFM sync word until it matches.
- `decode_mfm_sector_with_checksum`: Checks the sync word in memory and then reads blocks of longwords through the sector-read routine, XOR-combining pairs into a checksum masked to every other bit.
- `return_from_subroutine`: This routine is empty and performs no operations before returning.
- `copy_decoded_sector_bytes`: Copies decoded bytes into a destination range, XOR-combining longwords into a checksum for each block of 128 longwords and comparing it with an expected value.
- `copy_decoded_sector_bytes_2`: Runs the same block checksum loop with a different copy stride, comparing each 128-longword block against the expected value.
- `shift_and_branch`: Shifts register d0 right by one bit, moves the value in a4 to a0, and performs a short branch.
- `return_error_status`: returns a value representing a failure status to the caller.
- `scan_for_disk_sync_marker`: Reads 16-bit words from the input pointer until it finds the standard MFM sync word, then calls two subroutines and returns zero.
- `call_two_subroutines_return_zero`: Calls two subroutines in sequence and returns zero, with no other work of its own.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `merge_odd_even_bit_streams`: Masks every other bit of two longwords, shifts the first masked value left by one bit, and combines the two with a bitwise OR. The mask pattern is the usual split of MFM data bits into odd and even streams.
- `decompress_back_reference_stream`: Decodes a bit stream of literal and back-reference codes, copying data backwards into the destination until the output pointer reaches the start.
- `tiny_moveq`: Small routine of 1 instruction that loads 1 into d0.
- `decrement_wrapping_counter_loop`: Decrements a byte counter in a loop for a count taken from a register, resetting it to the decimal value 32 when it reaches zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_cia_interrupt`: Checks bit 0 of a value read from a hardware register; if bit 0 is clear and bit 3 is set, it performs bitwise operations on a value from a hardware register, stores the result in a global variable, and modifies two other hardware registers before returning from an interrupt; otherwise, it clears bit 6 of a hardware register, stores a value in a global variable, and returns from an interrupt.
- `set_intreq_and_return`: Writes the value 7168 to a hardware register and returns from an interrupt.
- `set_intreq_and_return_2`: Writes the value 8192 to a hardware register and returns from an interrupt.
- `frag_move_cmp_beq_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a location in the code, then branches if the last result was zero, then returns.
- `xor_obfuscate_coppper_jmp_table`: Loads a 5-word table via PC-relative addressing and applies XOR-based transformations across its entries using values from offsets 0, 4, 8, 12, 16, and 20.
- `xor_table_values_write_cop1lch`: Loads a 32-bit value from offset 0 of a table pointed to by a0 and XORs it into the longwords at offsets 8, 16, 4 (via d0), 12, and 20 of that table.
- `frag_or_ori_moveq_lea_clr_dbra_rts`: Short code fragment that merges d0 into d0, then merges 120 into d4, then merges 0 into d7, then merges 164 into d4, then loads 31 into d0, then loads the address of a fixed memory address into a1, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_moveq_lea_move_dbra_rts`: Short code fragment that loads 15 into d0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_moveq_move_add_bra`: Short code fragment that loads 15 into d0, then copies the memory at a0 to d1, then adds d1 to d1, then jumps to another point in the code.
- `unreached_gap_fragment`: Unreached code in a data gap with no instruction listing available; its callers are short fragments that load constants and perform arithmetic on registers d0, d1, d5, and a1.
- `copy_bytes_loop_jump_table`: Loads a jump address from a table at pc-relative offset 3f0 into a2, sets d3 to 199, d4 to 3, and d5 to 39.
- `frag_move_neg_sub_dbra`: Short code fragment that copies the memory at a0 (advancing a0) to d2, then negates d1, then subtracts d1 from d5, then copies d2 to the memory at a1 (advancing a1), then loops back while counting down d1.
- `frag_subq_bpl_adda_lea_dbra_suba_rts`: Short code fragment that subtracts 1 from d5, then branches if the last result was not negative, then adds 8000 to a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d4, then subtracts 32000 from a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d3, then returns.
- `clear_intreq_and_return`: Decrements a 16-bit value in a global variable, masks bit 15 of a hardware register, writes the result to another hardware register, and returns from an interrupt.
