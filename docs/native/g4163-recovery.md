# Game 4163 (kingdoms of england (1989)(realism entertainment)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04163). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802304 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 68 of 68 named (0 author symbols), 68 of 68 described (9 by rule, 3 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 11 of 11 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 37888 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 890 of 890 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2670 |
| code | 2880 |
| data | 1612910 |
| padding | 36 |
| unused | 183808 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf:bootblock | 1 | 52 | 2 |
| logged disk load from Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf boot-block load | 1 | 838 | 66 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |
| Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf bytes 521216-559104 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- kingdoms of england (1989)(realism entertainment)(disk 1 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf: custom-format (non-DOS) disk, 1531 non-empty blocks: matched against track-loaded segments
- kingdoms of england (1989)(realism entertainment)(disk 2 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 2 of 2).adf: custom-format (non-DOS) disk, 1626 non-empty blocks: matched against track-loaded segments
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 1 64 KB pages each with >= 29491 distinct PCs executed, 4200 of its 5604 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op CAFE) A7=an address (A7)=an address, slid to exec.library -an address): 677 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- kingdoms of england (1989)(realism entertainment)(disk 1 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf: the boot block reads 5632 bytes from disk offset 11264 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- kingdoms of england (1989)(realism entertainment)(disk 1 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf: bytes 521216-559104 look like code no run loaded: recovered position-independently (load address unknown)
- kingdoms of england (1989)(realism entertainment)(disk 1 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf: 2 logged loads cover 43520 bytes of the image
- kingdoms of england (1989)(realism entertainment)(disk 1 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.38)
- kingdoms of england (1989)(realism entertainment)(disk 1 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf: blocks 1008-1008 (bytes 516096-516608) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.32)
- kingdoms of england (1989)(realism entertainment)(disk 1 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf: blocks 1010-1010 (bytes 517120-517632) outside the filesystem hold data, not code (opcode density 0.051, entropy 5.08)
- kingdoms of england (1989)(realism entertainment)(disk 1 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf: blocks 1012-1012 (bytes 518144-518656) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.13)
- kingdoms of england (1989)(realism entertainment)(disk 1 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf: blocks 1014-1016 (bytes 519168-520704) outside the filesystem hold data, not code (opcode density 0.017, entropy 2.65)
- kingdoms of england (1989)(realism entertainment)(disk 1 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf: blocks 1093-1093 (bytes 559616-560128) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.48)
- kingdoms of england (1989)(realism entertainment)(disk 1 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf: blocks 1095-1095 (bytes 560640-561152) outside the filesystem hold data, not code (opcode density 0.055, entropy 5.35)
- kingdoms of england (1989)(realism entertainment)(disk 1 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf: blocks 1097-1097 (bytes 561664-562176) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.59)
- kingdoms of england (1989)(realism entertainment)(disk 1 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf: blocks 1099-1101 (bytes 562688-564224) outside the filesystem hold data, not code (opcode density 0.018, entropy 3.00)
- kingdoms of england (1989)(realism entertainment)(disk 2 of 2)/Kingdoms of England (1989)(Realism Entertainment)(Disk 2 of 2).adf: blocks 2-1627 (bytes 1024-833536) outside the filesystem hold data, not code (opcode density 0.006, entropy 7.13)
- 1 never-loaded region(s), 37888 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 2 packed track region(s), 733696 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf:bootblock

- `boot_load_program_and_transfer`: Disables selected DMA, allocates a 5632-byte buffer, configures and performs disk input, opens intuition.library, loads code and transfers control.
- `release_boot_resources`: When stored library and I/O pointers exist, disables selected DMA, aborts and waits for I/O, frees 24218 bytes and closes the library.

### logged disk load from Kingdoms of England (1989)(Realism Entertainment)(Disk 1 of 2).adf boot-block load

- `install_library_and_worker_task`: Allocates and copies 4958 bytes, relocates vectors, creates a library and task with a 2192-byte stack, then frees the original block.
- `remove_task_and_return_five`: Calls another routine that sets a result value to decimal 5 and branches into a shared continuation, then removes the current task from the system via exec.RemTask using the Exec base.
- `set_result_one_and_branch`: Sets d0 to decimal 1 and branches forward into the shared continuation without calling or returning here.
- `set_result_two_and_branch`: Sets d0 to decimal 2 and branches forward into the shared continuation without touching any other register.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `clear_result_and_branch`: Sets d0 to zero and branches to the common continuation, with no call or return in this entry.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `copy_requested_disk_bytes`: Uses d3 as the requested count, prepares 512-byte disk transfers, calls two routines, copies returned bytes to a4 and returns the total in d0.
- `perform_io_preserving_inputs`: If d3 is nonzero, saves d1 and a1, calls the library vector, restores them, copies d3 to d0 and returns.
- `prepare_aligned_disk_read`: Limits d3 by remaining and requested bytes, aligns the disk offset to 512, fills command fields at a1 and advances the source position.
- `classify_disk_offset_range`: Compares d0 with decimal an address, sets d0 to 1 when at or above that boundary, then branches to shared code.
- `cycle_screen_selection_index`: Starts d0 at zero, checks three frame fields, calls a selector when none match and repeats through the listed branches.
- `select_first_screen_state`: Loads a1 from 130 bytes below a5, clears the word 418 bytes below a5 and returns.
- `advance_second_screen_choice`: Compares d0 with the word 396 bytes below a5, calls the selector when unequal and branches back to repeat the comparison.
- `select_second_screen_state`: Loads a1 from 48 bytes below a5, clears the word 416 bytes below a5 and returns.
- `open_choice_screen_and_draw`: Saves d2, d3 and a2, calls two setup entries, opens a screen, sets one palette colour and draws two rectangular image regions.
- `draw_first_panel_and_poll`: Copies a 12-by-7 region, tests event bit zero, calls its reader, clears that bit and selects the first result buffer when matched.
- `handle_second_panel_and_close`: Tests event bit one, reads and clears it, selects the second result buffer when matched, closes the screen and returns d6 in d0.
- `copy_rectangular_byte_rows`: Copies d2 bytes per row from a1 to a0, skips the remainder of each 40-byte destination row, repeats d3 rows and returns.
- `set_dimensions_and_branch`: Loads decimal 15 into d0 and decimal 40 into d1, then branches to the common operation entry.
- `match_command_and_allocate_node`: Decrements a frame counter, compares transformed command bytes with a table, allocates eight bytes and stores a data pointer plus a zero link.
- `scan_delimiters_and_flash_colour`: Advances a2 by eight, scans a0 for paired delimiter bytes, writes d0 to COLOR00, increments d0 by eight and repeats.
- `call_graphics_operation_counted`: Computes d1 times six in d2, opens graphics.library, repeatedly calls one vector while subtracting five, closes the library and returns.
- `open_dos_and_invoke_command`: Opens dos.library with version zero, places decimal 233 in d1 and jumps to the library vector at offset 30.
- `set_result_five_and_branch`: Sets d0 to decimal 5 and branches into the shared continuation, performing no call inside this two-instruction entry.
- `create_named_worker_task`: Checks whether text after a2 begins with main, chooses a 2000 or 6000 stack, allocates structures, initializes links and adds a task.
- `open_dos_for_worker_input`: Opens dos.library, reads d1 from offset 92 of the current task through a2 and jumps to the library vector at offset 222.
- `parse_worker_command_line`: Copies d1 to a2, dispatches hash-prefixed text to task creation, otherwise copies one token into a frame buffer and branches to command handling.
- `copy_next_command_token`: Skips leading spaces through a2, copies bytes into a0 until zero, space or linefeed, then leaves completion to the following entry.
- `terminate_token_then_dispatch_message`: Writes a terminating zero through a0 and returns at its first entry; following code allocates message structures and dispatches them through Exec.
- `send_message_and_wait_reply`: Allocates a 74-byte message record and a 34-byte reply port, initializes both via helper routines, stores initialization results into fields of the message record, optionally posts the message to a global port and waits for a reply on the reply port, then frees the port and conditionally frees the message if a type field equals 5, returning a value from the reply.
- `invoke_task_entry_and_free_chain`: Installs a temporary stack link, calls the indexed entry using fields from a4, restores task state and frees chained allocations through Exec.
- `initialize_disk_io_loop`: Opens dos.library, graphics.library, and intuition.library, allocates memory, initializes message ports, and submits asynchronous read requests to trackdisk.device.
- `frag_adda_jsr_movea_move_bra`: Short code fragment that adds d0 to a0 (2 times in a row), then adds the memory at a0 to a0, then calls the routine whose address is in a0, then copies the top of the stack to a1, then copies d0 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `submit_first_async_request`: Selects the structure 48 bytes below a5, stores command 9 and clears its data pointer, then jumps to the I/O library vector.
- `submit_optional_second_request`: Returns immediately when the availability word is zero; otherwise sets command 9 in the second structure, clears its data pointer and jumps.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `read_first_disk_signature`: Issues commands 14, 5 and 2 through the first request, configures a 512-byte transfer and records failure as minus one.
- `classify_first_disk_header`: Clears the first result word, compares the loaded header against two signatures, stores result 1 for the second signature and branches onward.
- `clear_first_disk_type`: Clears the word 396 bytes below a5 and returns without changing any listed data register.
- `read_second_disk_signature`: Issues commands 14, 5 and 2 through the second request, points it at the 512-byte buffer and records failure separately.
- `classify_second_disk_header`: Clears the second result word, compares the loaded header with two signatures, stores result 1 for the second and branches onward.
- `clear_second_disk_type`: Clears the word 398 bytes below a5 and returns, distinguishing the second drive classification state.
- `start_both_disk_requests`: Copies a5 to a1, calls the first request starter, restores a1, tests the second-drive word and conditionally branches to its starter.
- `signal_first_request_or_reply`: If the status byte is nonzero, sets event bit zero and returns; otherwise adjusts a1 and jumps to reply the queued message.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `signal_second_request_or_reply`: If the status byte is nonzero, sets event bit one and returns; otherwise selects the second record and jumps to reply its message.
- `call_library_vector_366_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `mark_special_message_type`: Compares the longword at offset 26 from a2 with decimal 40, stores minus one in the frame counter on equality and returns.
- `open_trackdisk_device`: Initializes a port and 48-byte request, stores a2 at request offset 14, selects trackdisk.device and jumps to Exec OpenDevice.
- `close_device_and_free_port`: Loads ExecBase, closes the request in a2, replaces a2 with its port pointer and branches to the port cleanup entry.
- `initialize_message_port`: Clears 34 bytes at a2, allocates a signal, fills node and task fields, initializes the embedded list links and returns.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `clear_d0_bytes_at_a0`: Writes zero bytes through a0 while decrementing d0 until zero, then returns with a0 advanced by the cleared length.
- `initialize_seventy_four_byte_record`: Clears 74 bytes beginning at a2, stores decimal 74 at offset 18 and returns.
- `load_hunk_file_and_return_base`: Calls command lookup, stores its result, initializes a frame workspace, invokes the hunk loader and returns the first loaded base longword.
- `dispatch_amigados_hunk_type`: Reads a hunk value, compares it with six AmigaDOS hunk type codes, branches to the matching loader or drops the saved return address.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `skip_hunk_longwords`: Reads a count, repeatedly reads and discards that many additional longwords, then branches back to process the next hunk.
- `allocate_hunk_segments`: Reads segment bounds and sizes, allocates each segment with flags from the size, stores payload pointers and links allocation headers.
- `branch_to_read_next_hunk_word`: Branches directly to the shared longword reader without modifying any register in this entry.
- `load_hunk_data_words`: Advances the segment index, selects its destination, reads a count and copies that many longwords from the stream into memory.
- `apply_hunk_relocations`: Reads relocation groups, selects a loaded segment base, reads offsets and adds the base to corresponding destination longwords.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `read_hunk_stream_longword`: Subtracts four from d7, refills when the buffer is exhausted, otherwise loads the next longword through a4 into d0 and returns.
- `refill_hunk_input_buffer`: Saves d0 through d6 and a0 through a3, reads up to 512 bytes into the frame buffer, restores registers and returns minus one on failure.
