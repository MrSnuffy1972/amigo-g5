# Game 6394 (pipe master ii (1993)(h. mueller)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06394). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901648 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 37 of 37 named (0 author symbols), 37 of 37 described (9 by rule, 25 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 932 of 932 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1129 of 1129 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 191611 |
| code | 4898 |
| data | 23611 |
| padding | 1080 |
| unused | 680448 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Pipe Master II (1993)(H. Mueller).adf:PipeMasterII | 2 | 1117 | 34 |
| Pipe Master II (1993)(H. Mueller).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |

## Cases handled

- 6 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- pipe master ii (1993)(h. mueller)/Pipe Master II (1993)(H. Mueller).adf: blocks 212-212 (bytes 108544-109056) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.81)
- pipe master ii (1993)(h. mueller)/Pipe Master II (1993)(H. Mueller).adf: blocks 215-215 (bytes 110080-110592) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.73)
- pipe master ii (1993)(h. mueller)/Pipe Master II (1993)(H. Mueller).adf: blocks 217-217 (bytes 111104-111616) outside the filesystem hold data, not code (opcode density 0.004, entropy 0.54)
- pipe master ii (1993)(h. mueller)/Pipe Master II (1993)(H. Mueller).adf: blocks 883-884 (bytes 452096-453120) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.64)
- pipe master ii (1993)(h. mueller)/Pipe Master II (1993)(H. Mueller).adf: blocks 1154-1154 (bytes 590848-591360) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.73)
- pipe master ii (1993)(h. mueller)/Pipe Master II (1993)(H. Mueller).adf: blocks 1157-1157 (bytes 592384-592896) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.77)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Pipe Master II (1993)(H. Mueller).adf:PipeMasterII

- `initialize_game_system`: Initializes system resources including graphics and audio hardware, sets up interrupt servers, and configures DMA and audio registers.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `frag_movem_moveq_rts`: Short code fragment that saves registers on the stack, then restores saved registers from the stack, then loads 255 into d0, then returns.
- `handle_input_event`: Reads a byte from a global variable, processes it through another routine three times, then writes it back to a table.
- `check_input_condition`: Compares a byte value with itself and returns immediately if they are equal, otherwise continues execution.
- `format_number_string`: Initializes a string buffer with repeated characters when the input value is zero, otherwise performs division and bit manipulation operations to convert a number into a character representation stored in a global buffer.
- `update_bit_pattern`: Clears and sets bits in a global variable based on division and multiplication operations performed on input coordinates, then compares the result with a global value.
- `set_bit_pattern`: Clears and sets bits in memory locations using bit manipulation operations based on input coordinates and a global variable's state.
- `manage_pipe_animation`: Manages pipe animation state by decrementing a counter and updating coordinates based on bit pattern checks.
- `process_coordinate_sequence`: Processes coordinate values through different routines based on the value of a global variable, then sets a specific memory location to one after completing the sequence.
- `decrement_and_process`: Decrements a counter and processes coordinate values through another routine, then decrements another counter and clears a memory location before returning.
- `increment_and_process_2`: Increments a counter and processes coordinate values through another routine, then decrements another counter and sets a memory location to value 2 before returning.
- `decrement_and_process_3`: Decrements a counter and processes coordinate values through another routine, then increments another counter and sets a memory location to value 3 before returning.
- `increment_and_process_4`: Increments a counter and processes coordinate values through another routine, then decrements another counter and sets a memory location to value 1 before returning.
- `initialize_audio_entry`: Initializes an audio entry structure with input parameters when a global counter is not zero, updating pointers and incrementing a global counter while checking against a limit.
- `process_audio_channels`: Processes audio channel data by decrementing counters, setting up audio registers when counters reach zero, and managing bit flags for DMA control based on input values.
- `initialize_pipe_data`: Clears a buffer with zeros, performs bit testing on a global variable, and conditionally stores several memory addresses and values into offsets of a structure pointed to by a6.
- `load_pipe_coordinates`: Loads memory addresses from tables, performs bit testing on a global variable, and conditionally stores calculated addresses and values into offsets of a structure pointed to by a6.
- `setup_sprite_data`: Calls another routine, sets up several memory locations with fixed values, computes pointer addresses using multiplication and addition operations, and writes the computed addresses to memory locations.
- `configure_audio_parameters`: Calls another routine, sets up several memory locations with fixed values, conditionally updates pointers based on comparison results, and stores calculated addresses into memory locations.
- `setup_sprite_pointers`: Initializes several memory locations with fixed values, computes pointer addresses using multiplication and addition operations, and stores the computed addresses in memory.
- `update_coordinates`: Processes coordinate values by shifting, adding, and masking bits in a global variable, then stores computed results to specific memory locations based on comparison results.
- `update_joystick_input`: Reads joystick input from hardware registers and updates multiple global variables based on bit tests and conditional logic, including counters and state flags.
- `update_counter_state`: Updates a counter and manages state transitions based on comparison results, clearing or setting specific memory locations when conditions are met.
- `frag_cmpi_bne_bsr_dbra_rts`: Short code fragment that compares a fixed memory address with 254, then branches if the last result was not zero, then compares a fixed memory address with 255, then branches if the last result was not zero, then calls another routine, then loops back while counting down d0, then returns.
- `frag_moveq_bsr_tst_bpl_rts`: Short code fragment that loads 0 into d0, then calls another routine (2 times in a row), then tests a fixed memory address, then branches if the last result was not negative, then returns.
- `frag_move_bsr_lea_rts`: Short code fragment that copies a location in the code to d2, then calls another routine, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_move_bsr_lea_rts_2`: Short code fragment that copies a location in the code to d2, then calls another routine, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_move_bsr_lea_rts_3`: Short code fragment that copies a location in the code to d2, then calls another routine, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `copy_character_data`: Copies character data from a lookup table to multiple memory locations with fixed offsets, advancing pointers through a loop until encountering a null byte.
- `setup_rendering_context`: Initializes several memory locations with fixed values and sets up pointer addresses in a structure, then calls another routine to test a bit pattern before returning.
- `setup_rendering_context_2`: Initializes several memory locations with fixed values and sets up pointer addresses in a structure, then calls another routine to test a bit pattern before returning.
- `frag_move_movea_moveq_cmpa_blt_lea_rts`: Short code fragment that copies a0 to the stack, then copies a location in the code to a0, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then compares a0 with an address, then branches if the comparison was less, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the top of the stack to a0, then returns.
- `update_state_machine`: Updates state variables based on conditional logic, performs bit operations on global variables, and calls other routines in a loop until reaching a specific condition.

### Pipe Master II (1993)(H. Mueller).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
