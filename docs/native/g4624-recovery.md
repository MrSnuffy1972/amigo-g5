# Game 4624 (oxxonian (1988)(time warp)[cr pna]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04624). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (905456 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 50 of 50 named (0 author symbols), 50 of 50 described (28 by rule, 7 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 365 of 365 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1163 of 1163 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3598 |
| code | 3978 |
| data | 644615 |
| padding | 2385 |
| unused | 250880 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Oxxonian (1988)(Time Warp)[cr PNA].adf:colo1 | 2 | 106 | 4 |
| map | 1 | 3 | 1 |
| Oxxonian (1988)(Time Warp)[cr PNA].adf:action_game | 2 | 16 | 1 |
| setmap | 13 | 627 | 33 |
| type | 2 | 117 | 2 |
| Oxxonian (1988)(Time Warp)[cr PNA].adf:strategy_game | 2 | 16 | 1 |
| Oxxonian (1988)(Time Warp)[cr PNA].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 258 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 1 |

## Cases handled

- runtime segment an address: 254 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 33-42 (bytes 16896-22016) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.63)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 55-64 (bytes 28160-33280) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.53)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 77-86 (bytes 39424-44544) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.46)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 99-108 (bytes 50688-55808) outside the filesystem hold data, not code (opcode density 0.009, entropy 4.84)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 121-130 (bytes 61952-67072) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.18)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 143-152 (bytes 73216-78336) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.30)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 165-174 (bytes 84480-89600) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.05)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 187-196 (bytes 95744-100864) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.53)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 209-218 (bytes 107008-112128) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.76)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 231-240 (bytes 118272-123392) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.19)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 253-262 (bytes 129536-134656) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.45)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 275-284 (bytes 140800-145920) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.67)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 297-306 (bytes 152064-157184) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.30)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 319-328 (bytes 163328-168448) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.39)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 341-350 (bytes 174592-179712) outside the filesystem hold data, not code (opcode density 0.008, entropy 3.95)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 363-372 (bytes 185856-190976) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.39)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 385-394 (bytes 197120-202240) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.70)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 407-416 (bytes 208384-213504) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.43)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 429-438 (bytes 219648-224768) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.68)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 451-460 (bytes 230912-236032) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.09)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 473-482 (bytes 242176-247296) outside the filesystem hold data, not code (opcode density 0.024, entropy 5.40)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 495-495 (bytes 253440-253952) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.32)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 561-570 (bytes 287232-292352) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.31)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 583-592 (bytes 298496-303616) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.57)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 605-614 (bytes 309760-314880) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.21)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 627-627 (bytes 321024-321536) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.00)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 649-658 (bytes 332288-337408) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.53)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 671-680 (bytes 343552-348672) outside the filesystem hold data, not code (opcode density 0.001, entropy 1.85)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 693-702 (bytes 354816-359936) outside the filesystem hold data, not code (opcode density 0.001, entropy 3.96)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 715-724 (bytes 366080-371200) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.32)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 737-737 (bytes 377344-377856) outside the filesystem hold data, not code (opcode density 0.008, entropy 2.85)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 759-768 (bytes 388608-393728) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.33)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 781-790 (bytes 399872-404992) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.90)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 803-812 (bytes 411136-416256) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.94)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 825-834 (bytes 422400-427520) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.76)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 891-892 (bytes 456192-457216) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.57)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 913-922 (bytes 467456-472576) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.70)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 935-944 (bytes 478720-483840) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.93)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 957-966 (bytes 489984-495104) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.86)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 979-988 (bytes 501248-506368) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.17)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1001-1010 (bytes 512512-517632) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.19)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1023-1032 (bytes 523776-528896) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.84)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1045-1054 (bytes 535040-540160) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.87)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1067-1076 (bytes 546304-551424) hold ASCII text
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1089-1098 (bytes 557568-562688) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.00)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1111-1120 (bytes 568832-573952) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.90)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1133-1142 (bytes 580096-585216) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.69)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1155-1164 (bytes 591360-596480) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.97)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1177-1186 (bytes 602624-607744) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.12)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1199-1208 (bytes 613888-619008) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.66)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1221-1230 (bytes 625152-630272) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.86)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1243-1252 (bytes 636416-641536) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.44)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1265-1274 (bytes 647680-652800) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.85)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1287-1296 (bytes 658944-664064) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.37)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1309-1318 (bytes 670208-675328) hold ASCII text
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1331-1340 (bytes 681472-686592) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.83)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1353-1362 (bytes 692736-697856) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.57)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1375-1384 (bytes 704000-709120) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.50)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1397-1406 (bytes 715264-720384) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.69)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1419-1428 (bytes 726528-731648) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.28)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1441-1450 (bytes 737792-742912) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.76)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1463-1472 (bytes 749056-754176) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.89)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1485-1494 (bytes 760320-765440) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.92)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1507-1516 (bytes 771584-776704) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.11)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1529-1538 (bytes 782848-787968) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.32)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1551-1560 (bytes 794112-799232) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.58)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1573-1582 (bytes 805376-810496) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.27)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1595-1604 (bytes 816640-821760) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.85)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1617-1626 (bytes 827904-833024) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.05)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1639-1639 (bytes 839168-839680) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.87)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1641-1648 (bytes 840192-844288) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.73)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1661-1670 (bytes 850432-855552) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.03)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1683-1692 (bytes 861696-866816) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.03)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1705-1714 (bytes 872960-878080) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.98)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1727-1736 (bytes 884224-889344) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.51)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf: blocks 1749-1758 (bytes 895488-900608) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.26)
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf:action_game: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- oxxonian (1988)(time warp)[cr pna]/Oxxonian (1988)(Time Warp)[cr PNA].adf:strategy_game: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- `resolve_keymap_name_and_open` (setmap): Chooses a keymap name from the icon tool types, a command-line argument or the default, and converts it to lower case. Kind: keymap name resolution and file open with fallbacks. Pass path: The routine resolves a keymap name (e.g. 'KEYMAP=usa') via Info menu input, opens the corresponding keymap file, and proceeds with normal execution if successful; the check passes when a valid keymap is found and opened, taking the branch t.

## Functions


### Oxxonian (1988)(Time Warp)[cr PNA].adf:colo1

- `frag_movem_bsr_move_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies an address to a fixed memory address, then calls another routine, then restores saved registers from the stack, then loads 0 into d0, then returns.
- `copy_and_shift_data`: Copies data from a source table to a destination, shifting bits right and storing the result in a global variable.
- `rotate_and_store`: Rotates a 32-bit value right by one bit, stores the high byte of the original value into a global variable, and returns the rotated value with the most significant bit set.
- `process_data_loop`: Processes data through a loop that shifts bits and calls other routines, updating counters and handling conditional branches based on byte comparisons.

### map

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Oxxonian (1988)(Time Warp)[cr PNA].adf:action_game

- `initialize_hardware`: Sets up hardware registers including DMA control and color settings, then stores register contents to a global memory area.

### setmap

- `initialize_game`: Initializes game resources by setting up global variables, opening a file handle, and preparing data structures for further processing.
- `cleanup_library`: Closes a library if it exists, and replies to a message if one is present, before returning a value from the stack.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `invoke_optional_handle_routines`: Calls a routine with each of several global handle values when they are set, passing one global by reference, then always calls it with a fixed handle and the incoming argument.
- `store_arguments_and_call_helpers`: Stores its two arguments into two global variables, then calls one helper with a fixed set of arguments that includes a global address and constants.
- `resolve_keymap_name_and_open`: Chooses a keymap name from the icon tool types, a command-line argument or the default, and converts it to lower case.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_head`: Library stub: loads its arguments and the exec library base, calls AddHead and returns its result to the caller.
- `call_find_name`: Library stub: loads its arguments and the exec library base, calls FindName and returns its result to the caller.
- `call_find_task`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_alloc_signal`: Library stub: loads its arguments and the exec library base, calls AllocSignal and returns its result to the caller.
- `call_free_signal`: Library stub: loads its arguments and the exec library base, calls FreeSignal and returns its result to the caller.
- `call_put_msg`: Library stub: loads its arguments and the exec library base, calls PutMsg and returns its result to the caller.
- `call_wait_port`: Library stub: loads its arguments and the exec library base, calls WaitPort and returns its result to the caller.
- `call_close_library`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `call_open_device`: Library stub: loads its arguments and the exec library base, calls OpenDevice and returns its result to the caller.
- `call_close_device`: Library stub: loads its arguments and the exec library base, calls CloseDevice and returns its result to the caller.
- `call_do_i_o`: Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller.
- `call_open_resource`: Library stub: loads its arguments and the exec library base, calls OpenResource and returns its result to the caller.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `frag_move_pea_jsr_lea_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then pushes the address of the memory at an offset from a7 onto the stack, then copies d2 to the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies the top of the stack to d2, then returns.
- `call_global_library_function`: Calls one library function through a library base read from a global variable at a fixed offset, passing no arguments, and returns.
- `format_string_via_rawdofmt_then_output`: Calls exec RawDoFmt with a format template and arguments into a 140-byte stack buffer, measures the resulting string length and passes it to the output routine.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Oxxonian (1988)(Time Warp)[cr PNA].adf:strategy_game

- `setup_system`: Initializes system hardware registers similar to routine R1, then stores register contents to another global memory area.

### Oxxonian (1988)(Time Warp)[cr PNA].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_copper_list_and_dma`: Builds a copper list and a table of display values in memory, clears a block of memory and writes the custom chip registers to set up the copper, DMA and interrupt enables.
- `wait_and_program_blitter`: Swaps two stored values, waits until the blitter busy flag clears, then writes blitter registers with masks and a fixed control word for a copy operation.
- `program_blitter_row_entries`: Waits until the blitter is idle, writes mask and control values into its registers, then programs a sequence of row address entries computed from the inputs.
- `advance_cursor_copy_record`: Counts down a delay counter and, every seventh call, advances a cursor through a byte table to its next entry.
- `program_blitter_fill_setup`: Waits for the blitter to become idle, then writes zero and constant words to its registers and address values to its pointer fields, setting up a fixed blit.
- `update_wave_offsets_table`: Updates a table of positions with wrap-around steps, reversing their direction on a periodic counter.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_movea_jsr_move_jmp`: Short code fragment that loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then copies an address to d1, then loads 0 into d2, then loads 0 into d3, then copies 5120 to a6, then calls another routine, then jumps to another point in the code.
