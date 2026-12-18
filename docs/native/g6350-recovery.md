# Game 6350 (munsters, the (1988)(addictive)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06350). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 1 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 10 of 10 named (0 author symbols), 10 of 10 described (2 by rule, 4 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 118 of 118 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 166 of 166 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 162 |
| data | 1886 |
| unused | 899072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Munsters, The (1988)(Addictive).adf:bootblock | 1 | 31 | 3 |
| logged disk load from Munsters, The (1988)(Addictive).adf boot-block load | 1 | 135 | 7 |

## Cases handled

- extended reference run ignored: it does not re-execute 64 of the 124 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- munsters, the (1988)(addictive)/Munsters, The (1988)(Addictive).adf: the boot block reads 3584 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- prefix run f150 ignored: it logged 121234 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121234 PCs the canonical run never executed (not a prefix of it)
- munsters, the (1988)(addictive)/Munsters, The (1988)(Addictive).adf: 1 logged loads cover 0 bytes of the image

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Munsters, The (1988)(Addictive).adf:bootblock

- `boot_load_and_copy_code`: Calls a subroutine to perform an initial disk read via DoIO, then reconfigures the IORequest in a1 with length 1024 and command 2 and calls exec.DoIO again.
- `frag_move_jmp`: Short code fragment that copies 20081 to a fixed memory address, then jumps to another point in the code.
- `issue_disk_read_via_doio`: Sets up an IORequest in a1 for command 2 (disk read) with length a fixed address, sector count 3584, and other parameters, then calls exec.DoIO through the executive base.

### logged disk load from Munsters, The (1988)(Addictive).adf boot-block load

- `init_game_and_launch_chip_program`: Disables disk DMA, clears 16384 bytes of chip memory starting at address 40000 decimal, opens graphics.library (referenced by name in a string) and loads a copper list from a table into chip memory, then waits for the disk status to become non-negative and derives a state from a counter.
- `wait_while_status_nonnegative`: Calls a routine repeatedly while a status word is non-negative, then returns.
- `scan_string_then_call_library`: Calls the library routine at offset 240, scans a string from a fixed offset to its terminating zero, and calls the library routine at offset 60.
- `derive_state_from_counter`: Takes the top two bits of a counter word as a state value, scales it by sixteen and writes four derived values into cells at fixed offsets.
- `copy_four_bytes_from_table`: Copies four bytes from a table at an offset scaled by four into the buffer that the address register points to.
- `init_sprite_type_flags`: Stores the constant a fixed address into eleven global memory locations and then stores the constant a fixed address into three additional global memory locations, before branching to another routine.
- `frag_move_movea_jmp`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address (2 times in a row), then copies 16384 to a6, then jumps to the address in a6.
