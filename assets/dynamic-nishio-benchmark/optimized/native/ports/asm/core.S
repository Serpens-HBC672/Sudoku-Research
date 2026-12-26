/*
 * Handwritten x86-64 System V assembly implementation of archived Dynamic Nishio.
 * All solver functions in this file. Geometry tables only are supplied by wrapper.c.
 * Int32 board/position/fact masks, low nine bits significant. Assembly uses POPCNT,
 * TZCNT, BLSR, SHLX and REP MOVSQ/STOSQ. No compiler-generated solver or helper.
 * Keep exact first-hit order; use incrementally maintained unit position masks
 * to search Hidden Single, locked candidates, hidden subsets, fish directly.
 * Branch clones copy valid derived state then reset fact history. Naked/hidden
 * singleton indexes and monotone exhaustion flag update on mask transitions.
 * Facts in Action are packed (cell << 4) | zero-based digit. All loops below
 * operate on the original search state; no puzzle-specific precomputed deductions.
 */
.intel_syntax noprefix
.text
.equ M,324
.equ UD,648
.equ PL,1620
.equ TRUE,1728
.equ FALSE,2052
.equ NS,2376
.equ HS,2392
.equ BAD,2424
.equ STATE_SIZE,2432
.equ BOARD_SIZE,648
.equ ACT_SIZE,344

.macro enter bytes=0
 push rbp
 push rbx
 push r12
 push r13
 push r14
 push r15
 mov rbp,rsp
 sub rsp,\bytes+8
.endm
.macro leave_ret
 mov rsp,rbp
 pop r15
 pop r14
 pop r13
 pop r12
 pop rbx
 pop rbp
 ret
.endm

/* append all digits in mask (ascending); clobbers rax,rcx,rdx,r8. */
add_mask:
 test edx,edx
 jz .Ladd_done
 shl esi,4
 mov r8d,[rdi+4]
.Ladd_loop:
 tzcnt ecx,edx
 lea eax,[rsi+rcx]
 mov [rdi+r8*4+8],eax
 inc r8d
 blsr edx,edx
 jnz .Ladd_loop
 mov [rdi+4],r8d
.Ladd_done:
 ret

/* Board/State, Action */
naked_single:
 mov qword ptr [rsi],1
 mov rax,[rdi+NS]
 test rax,rax
 jnz .Lns_lo
 mov rax,[rdi+NS+8]
 test rax,rax
 jz .Lns_no
 tzcnt rcx,rax
 add ecx,64
 jmp .Lns_hit
.Lns_lo:
 tzcnt rcx,rax
.Lns_hit:
 tzcnt edx,[rdi+M+rcx*4]
 shl ecx,4
 or ecx,edx
 mov [rsi+8],ecx
 mov dword ptr [rsi+4],1
 mov eax,1
 ret
.Lns_no:
 xor eax,eax
 ret

hidden_single:
 mov qword ptr [rsi],1
 xor ecx,ecx
.Lhs_words:
 mov rax,[rdi+HS+rcx*8]
 test rax,rax
 jnz .Lhs_hit
 inc ecx
 cmp ecx,4
 jb .Lhs_words
 xor eax,eax
 ret
.Lhs_hit:
 tzcnt rdx,rax
 shl ecx,6
 add ecx,edx
 tzcnt r8d,[rdi+UD+rcx*4]
 mov eax,ecx
 xor edx,edx
 mov r9d,9
 div r9d
 sub ecx,edx
 add ecx,r8d
 mov eax,[cells+rcx*4]
 shl eax,4
 or eax,edx
 mov [rsi+8],eax
 mov dword ptr [rsi+4],1
 mov eax,1
 ret

/* AVX-512 confinement prefilter. A 16-lane vector finds all masks
 * with >=2 positions and wholly confined to one 3-position group, plus
 * column groups for a box. Then use geometry classes, enumerate q in
 * ascending order, pointing row before column, followed by claiming.
 * Ignore padded tail lanes explicitly; all loads within allocated State.
 */
.section .rodata
.align 4
.Lones: .long 1
.Lgrp0: .long 504
.Lgrp1: .long 455
.Lgrp2: .long 63
.Lcol0: .long 438
.Lcol1: .long 365
.Lcol2: .long 219
.text
.macro confine box
 vmovdqu32 zmm0,[r12+UD+r14*4]
 vpsubd zmm1,zmm0,DWORD PTR .Lones[rip]{1to16}
 vptestmd k1,zmm0,zmm1  # >= 2 bits
 vptestnmd k2,zmm0,DWORD PTR .Lgrp0[rip]{1to16}
 vptestnmd k3,zmm0,DWORD PTR .Lgrp1[rip]{1to16}
 korw k2,k2,k3
 vptestnmd k3,zmm0,DWORD PTR .Lgrp2[rip]{1to16}
 korw k2,k2,k3
 .if \box
 vptestnmd k3,zmm0,DWORD PTR .Lcol0[rip]{1to16}
 korw k2,k2,k3
 vptestnmd k3,zmm0,DWORD PTR .Lcol1[rip]{1to16}
 korw k2,k2,k3
 vptestnmd k3,zmm0,DWORD PTR .Lcol2[rip]{1to16}
 korw k2,k2,k3
 .endif
 kandw k2,k2,k1
 kmovw r15d,k2
.endm
locked:
 enter 32
 mov r12,rdi
 mov r13,rsi
 mov qword ptr [r13],0
 mov r14d,162
.Llock_block:
 confine 1
 cmp r14d,242
 jne .Llock_bmask
 and r15d,1
.Llock_bmask:
 test r15d,r15d
 jz .Llock_bnext
 tzcnt eax,r15d
 blsr r15d,r15d
 add eax,r14d
 mov ebx,[r12+UD+rax*4] # position mask
 xor edx,edx
 mov ecx,9
 div ecx
 sub eax,18
 mov [rbp-4],eax          # box index
 mov [rbp-8],edx          # digit
 # pointing row
 movzx ecx,byte ptr [gclass+rbx]
 cmp ecx,255
 je .Llock_col
 lea eax,[rax+rax*2]
 add eax,ecx
 mov edx,[row_target+rax*4]
 lea eax,[rdx+rdx*8]
 add eax,[rbp-8]
 mov r8d,[r12+UD+rax*4]
 mov eax,[rbp-4]
 and r8d,[row_outside+rax*4]
 jnz .Llock_emit
.Llock_col:
 movzx ecx,byte ptr [cclass+rbx]
 cmp ecx,255
 je .Llock_bmask
 mov eax,[rbp-4]
 lea eax,[rax+rax*2]
 add eax,ecx
 mov edx,[col_target+rax*4]
 lea eax,[rdx+rdx*8]
 add eax,[rbp-8]
 mov r8d,[r12+UD+rax*4]
 mov eax,[rbp-4]
 and r8d,[col_outside+rax*4]
 jnz .Llock_emit
 jmp .Llock_bmask
.Llock_bnext:
 add r14d,16
 cmp r14d,243
 jb .Llock_block
 xor r14d,r14d
.Llock_lblock:
 confine 0
 cmp r14d,160
 jne .Llock_lmask
 and r15d,3
.Llock_lmask:
 test r15d,r15d
 jz .Llock_lnext
 tzcnt eax,r15d
 blsr r15d,r15d
 add eax,r14d
 mov ecx,[r12+UD+rax*4]
 movzx ebx,byte ptr [gclass+rcx]
 xor edx,edx
 mov ecx,9
 div ecx
 mov [rbp-4],eax       # claiming row or col global id
 mov [rbp-8],edx
 lea eax,[rax+rax*2]
 add eax,ebx
 mov edx,[claim_target+rax*4]
 lea eax,[rdx+rdx*8]
 add eax,[rbp-8]
 mov r8d,[r12+UD+rax*4]
 mov eax,[rbp-4]
 and r8d,[claim_outside+rax*4]
 jnz .Llock_emit
 jmp .Llock_lmask
.Llock_lnext:
 add r14d,16
 cmp r14d,162
 jb .Llock_lblock
 xor eax,eax
 vzeroupper
 leave_ret
.Llock_emit:
 lea edx,[rdx+rdx*8]
 mov ecx,[rbp-8]
 xor ebx,ebx
.Llock_append:
 tzcnt eax,r8d
 add eax,edx
 mov eax,[cells+rax*4]
 shl eax,4
 or eax,ecx
 mov [r13+rbx*4+8],eax
 inc ebx
 blsr r8d,r8d
 jnz .Llock_append
 mov [r13+4],ebx
 mov eax,1
 vzeroupper
 leave_ret

/* Candidate subset of k cells. Enumerate fixed geometric combinations in
 * the reference lexicographic order, filtering by the eligible position mask.
 * rdi=s, rsi=a, edx=k.
 */
naked_subset:
 enter 64
 mov r12,rdi
 mov r13,rsi
 mov r15d,edx
 mov qword ptr [r13],0
 lea rbx,[combos2]
 mov dword ptr [rbp-4],36
 cmp r15d,2
 je .Lna_start
 lea rbx,[combos3]
 mov dword ptr [rbp-4],84
.Lna_start:
 xor r14d,r14d
.Lna_unit:
 lea eax,[r14+r14*8]
 mov [rbp-8],eax                # unit cell offset
 xor r8d,r8d                    # eligible
 xor ecx,ecx
.Lna_elig:
 lea eax,[rax]                  # reload cells index below
 mov eax,[rbp-8]
 add eax,ecx
 mov eax,[cells+rax*4]
 mov edx,[r12+M+rax*4]
 popcnt edx,edx
 cmp edx,2
 jb .Lna_elig_next
 cmp edx,r15d
 ja .Lna_elig_next
 bts r8d,ecx
.Lna_elig_next:
 inc ecx
 cmp ecx,9
 jb .Lna_elig
 popcnt eax,r8d
 cmp eax,r15d
 jb .Lna_unit_next
 mov [rbp-12],r8d
 mov dword ptr [rbp-16],0
.Lna_combo:
 mov eax,[rbp-16]
 mov edx,[rbx+rax*4]
 mov [rbp-20],edx              # combo mask
 mov eax,edx
 and eax,[rbp-12]
 cmp eax,edx
 jne .Lna_combo_next
 xor r8d,r8d                    # union
.Lna_union:
 tzcnt ecx,edx
 add ecx,[rbp-8]
 mov eax,[cells+rcx*4]
 or r8d,[r12+M+rax*4]
 blsr edx,edx
 jnz .Lna_union
 popcnt eax,r8d
 cmp eax,r15d
 jne .Lna_combo_next
 mov [rbp-24],r8d
 mov eax,[rbp-20]
 not eax
 and eax,511
 mov [rbp-28],eax
.Lna_erase:
 cmp dword ptr [rbp-28],0
 je .Lna_hit
 tzcnt ecx,[rbp-28]
 mov eax,[rbp-28]
 blsr eax,eax
 mov [rbp-28],eax
 add ecx,[rbp-8]
 mov esi,[cells+rcx*4]
 mov edx,[r12+M+rsi*4]
 and edx,[rbp-24]
 mov rdi,r13
 call add_mask
 jmp .Lna_erase
.Lna_hit:
 cmp dword ptr [r13+4],0
 jne .Lna_yes
.Lna_combo_next:
 inc dword ptr [rbp-16]
 mov eax,[rbp-16]
 cmp eax,[rbp-4]
 jb .Lna_combo
.Lna_unit_next:
 inc r14d
 cmp r14d,27
 jb .Lna_unit
 xor eax,eax
 leave_ret
.Lna_yes:
 mov eax,1
 leave_ret

/* Hidden subset of k digits. Candidate-position union from maintained UD.
 * For each qualifying combination, visit cells in original insertion order:
 * chosen digits ascending, positions ascending, first occurrence only.
 */
hidden_subset:
 enter 64
 mov r12,rdi
 mov r13,rsi
 mov r15d,edx
 mov qword ptr [r13],0
 lea rbx,[combos2]
 mov dword ptr [rbp-4],36
 cmp r15d,2
 je .Lhi_start
 lea rbx,[combos3]
 mov dword ptr [rbp-4],84
.Lhi_start:
 xor r14d,r14d
.Lhi_unit:
 lea eax,[r14+r14*8]
 mov [rbp-8],eax
 mov r9d,[r12+PL+r14*4]
 xor r8d,r8d
 xor ecx,ecx
.Lhi_elig:
 bt r9d,ecx
 jc .Lhi_elig_next
 mov eax,[rbp-8]
 add eax,ecx
 popcnt edx,[r12+UD+rax*4]
 cmp edx,2
 jb .Lhi_elig_next
 cmp edx,r15d
 ja .Lhi_elig_next
 bts r8d,ecx
.Lhi_elig_next:
 inc ecx
 cmp ecx,9
 jb .Lhi_elig
 popcnt eax,r8d
 cmp eax,r15d
 jb .Lhi_unit_next
 mov [rbp-12],r8d
 mov dword ptr [rbp-16],0
.Lhi_combo:
 mov eax,[rbp-16]
 mov edx,[rbx+rax*4]
 mov [rbp-20],edx              # chosen digit mask
 mov eax,edx
 and eax,[rbp-12]
 cmp eax,edx
 jne .Lhi_combo_next
 xor r8d,r8d
.Lhi_union:
 tzcnt ecx,edx
 add ecx,[rbp-8]
 or r8d,[r12+UD+rcx*4]
 blsr edx,edx
 jnz .Lhi_union
 popcnt eax,r8d
 cmp eax,r15d
 jne .Lhi_combo_next
 mov eax,[rbp-20]
 mov [rbp-24],eax
 mov dword ptr [rbp-28],0    # seen cells
.Lhi_digit:
 cmp dword ptr [rbp-24],0
 je .Lhi_hit
 tzcnt ecx,[rbp-24]
 mov eax,[rbp-24]
 blsr eax,eax
 mov [rbp-24],eax
 add ecx,[rbp-8]
 mov eax,[r12+UD+rcx*4]
 mov ecx,[rbp-28]
 not ecx
 and eax,ecx
 mov [rbp-32],eax
 or [rbp-28],eax
.Lhi_cell:
 cmp dword ptr [rbp-32],0
 je .Lhi_digit
 tzcnt ecx,[rbp-32]
 mov eax,[rbp-32]
 blsr eax,eax
 mov [rbp-32],eax
 add ecx,[rbp-8]
 mov esi,[cells+rcx*4]
 mov edx,[rbp-20]
 not edx
 and edx,[r12+M+rsi*4]
 mov rdi,r13
 call add_mask
 jmp .Lhi_cell
.Lhi_hit:
 cmp dword ptr [r13+4],0
 jne .Lhi_yes
.Lhi_combo_next:
 inc dword ptr [rbp-16]
 mov eax,[rbp-16]
 cmp eax,[rbp-4]
 jb .Lhi_combo
.Lhi_unit_next:
 inc r14d
 cmp r14d,27
 jb .Lhi_unit
 xor eax,eax
 leave_ret
.Lhi_yes:
 mov eax,1
 leave_ret

/* Fish k=2,3. Digit, row-bases then column-bases priority. Iterate base
 * combinations in lex order, cover units in first-occurrence order. For each
 * cover, the position index is the base unit index, so mask & ~base gives
 * exactly the reference eliminations in that unit.
 */
fish:
 enter 80
 mov r12,rdi
 mov r13,rsi
 mov r15d,edx
 mov qword ptr [r13],0
 lea rbx,[combos2]
 mov dword ptr [rbp-4],36
 cmp r15d,2
 je .Lfish_start
 lea rbx,[combos3]
 mov dword ptr [rbp-4],84
.Lfish_start:
 xor r14d,r14d           # d
.Lfish_digit:
 mov dword ptr [rbp-8],0 # base offset 0 or 9
.Lfish_axis:
 xor ecx,ecx
 xor r8d,r8d
.Lfish_elig:
 lea eax,[rcx]
 add eax,[rbp-8]
 lea eax,[rax+rax*8]
 add eax,r14d
 popcnt edx,[r12+UD+rax*4]
 cmp edx,2
 jb .Lfish_elig_next
 cmp edx,r15d
 ja .Lfish_elig_next
 bts r8d,ecx
.Lfish_elig_next:
 inc ecx
 cmp ecx,9
 jb .Lfish_elig
 popcnt eax,r8d
 cmp eax,r15d
 jb .Lfish_axis_next
 mov [rbp-12],r8d
 mov dword ptr [rbp-16],0
.Lfish_combo:
 mov eax,[rbp-16]
 mov edx,[rbx+rax*4]
 mov [rbp-20],edx
 mov eax,edx
 and eax,[rbp-12]
 cmp eax,edx
 jne .Lfish_combo_next
 xor r8d,r8d
.Lfish_union:
 tzcnt ecx,edx
 add ecx,[rbp-8]
 lea ecx,[rcx+rcx*8]
 add ecx,r14d
 or r8d,[r12+UD+rcx*4]
 blsr edx,edx
 jnz .Lfish_union
 popcnt eax,r8d
 cmp eax,r15d
 jne .Lfish_combo_next
 mov eax,[rbp-20]
 mov [rbp-24],eax        # remaining bases
 mov dword ptr [rbp-28],0 # seen cover
.Lfish_base:
 cmp dword ptr [rbp-24],0
 je .Lfish_hit
 tzcnt ecx,[rbp-24]
 mov eax,[rbp-24]
 blsr eax,eax
 mov [rbp-24],eax
 add ecx,[rbp-8]
 lea ecx,[rcx+rcx*8]
 add ecx,r14d
 mov eax,[r12+UD+rcx*4]
 mov ecx,[rbp-28]
 not ecx
 and eax,ecx
 mov [rbp-32],eax
 or [rbp-28],eax
.Lfish_cover:
 cmp dword ptr [rbp-32],0
 je .Lfish_base
 tzcnt ecx,[rbp-32]
 mov eax,[rbp-32]
 blsr eax,eax
 mov [rbp-32],eax
 mov eax,9
 sub eax,[rbp-8]
 add eax,ecx
 lea eax,[rax+rax*8]     # offset target unit
 mov [rbp-36],eax
 add eax,r14d
 mov edx,[r12+UD+rax*4]
 mov eax,[rbp-20]
 not eax
 and edx,eax
.Lfish_cell:
 test edx,edx
 jz .Lfish_cover
 tzcnt ecx,edx
 add ecx,[rbp-36]
 mov eax,[cells+rcx*4]
 shl eax,4
 or eax,r14d
 mov ecx,[r13+4]
 mov [r13+rcx*4+8],eax
 inc dword ptr [r13+4]
 blsr edx,edx
 jmp .Lfish_cell
.Lfish_hit:
 cmp dword ptr [r13+4],0
 jne .Lfish_yes
.Lfish_combo_next:
 inc dword ptr [rbp-16]
 mov eax,[rbp-16]
 cmp eax,[rbp-4]
 jb .Lfish_combo
.Lfish_axis_next:
 add dword ptr [rbp-8],9
 cmp dword ptr [rbp-8],18
 jb .Lfish_axis
 inc r14d
 cmp r14d,9
 jb .Lfish_digit
 xor eax,eax
 leave_ret
.Lfish_yes:
 mov eax,1
 leave_ret

/* Candidate updates. unit indexing: id*9+digit; touch indexing digit*27+id.
 * Clear position bit in three units, only touch if it was present.
 */
/* Unroll all three unit updates. Explicit mask indexing avoids slow
 * variable-offset memory bit-test read-modify-write.
 */
.macro clear_one offset
 mov r9d,[ids+r8*4+\offset]
 mov r10d,[pos+r8*4+\offset]
 lea eax,[r9+r9*8]
 add eax,edx
 andn r10d,r10d,[rdi+UD+rax*4]
 mov [rdi+UD+rax*4],r10d
 blsr r11d,r10d
 jnz .Lcu_next\@
 mov r11d,1
 shlx r11d,r11d,edx
 test [rdi+PL+r9*4],r11d
 jnz .Lcu_reset\@
 test r10d,r10d
 jnz .Lcu_single\@
 mov byte ptr [rdi+BAD],1
.Lcu_reset\@:
 mov ecx,eax
 shr eax,5
 mov r11d,1
 shlx r11d,r11d,ecx
 not r11d
 and [rdi+HS+rax*4],r11d
 jmp .Lcu_next\@
.Lcu_single\@:
 mov ecx,eax
 shr eax,5
 mov r11d,1
 shlx r11d,r11d,ecx
 or [rdi+HS+rax*4],r11d
.Lcu_next\@:
.endm
clear_unit:
 lea r8d,[rsi+rsi*2]
 clear_one 0
 clear_one 4
 clear_one 8
 mov eax,1
 ret

clear_candidate:
 mov eax,1
 shlx eax,eax,edx
 mov ecx,[rdi+M+rsi*4]
 test eax,ecx
 jz .Lcc_done
 andn eax,eax,ecx
 mov [rdi+M+rsi*4],eax
 blsr ecx,eax
 jnz .Lcc_update
 mov r8d,esi
 shr r8d,5
 mov ecx,1
 shlx ecx,ecx,esi
 test eax,eax
 jz .Lcc_bad
 or [rdi+NS+r8*4],ecx
 jmp .Lcc_update
.Lcc_bad:
 not ecx
 and [rdi+NS+r8*4],ecx
 mov byte ptr [rdi+BAD],1
.Lcc_update:
 jmp clear_unit
.Lcc_done:
 mov eax,1
 ret

/* Place digit0 (true fact verified by caller): update three unit position
 * maps, placed digits, then peer candidates in reference peer order.
 */
place:
 enter 16
 mov r12,rdi
 mov r13d,esi
 mov r14d,edx
 mov r15d,[r12+M+r13*4]
 # Install placed bits before clearing positions, avoiding transient exhaustion.
 lea eax,[r13+r13*2]
 mov edx,1
 shlx edx,edx,r14d
 mov ecx,[ids+rax*4]
 or [r12+PL+rcx*4],edx
 mov ecx,[ids+rax*4+4]
 or [r12+PL+rcx*4],edx
 mov ecx,[ids+rax*4+8]
 or [r12+PL+rcx*4],edx
.Lpl_clear:
 test r15d,r15d
 jz .Lpl_set
 tzcnt edx,r15d
 mov rdi,r12
 mov esi,r13d
 call clear_unit
 blsr r15d,r15d
 jmp .Lpl_clear
.Lpl_set:
 mov dword ptr [r12+M+r13*4],0
 lea eax,[r14+1]
 mov [r12+r13*4],eax
 mov eax,r13d
 shr eax,5
 mov ecx,1
 shlx ecx,ecx,r13d
 not ecx
 and [r12+NS+rax*4],ecx
 # Only peers actually carrying the digit need to be updated. Subsequent
 # unit scans observe already-cleared shared peers (equivalent dedup order).
 lea ebx,[r13+r13*2]
 lea r15d,[rbx+3]
.Lpl_unit:
 mov ecx,[ids+rbx*4]
 lea ecx,[rcx+rcx*8]
 mov [rbp-4],ecx
 add ecx,r14d
 mov eax,[r12+UD+rcx*4]
 mov [rbp-8],eax
.Lpl_peer:
 cmp dword ptr [rbp-8],0
 je .Lpl_peer_next
 tzcnt eax,[rbp-8]
 add eax,[rbp-4]
 mov esi,[cells+rax*4]
 mov eax,[rbp-8]
 blsr eax,eax
 mov [rbp-8],eax
 mov rdi,r12
 mov edx,r14d
 call clear_candidate
 jmp .Lpl_peer
.Lpl_peer_next:
 inc ebx
 cmp ebx,r15d
 jb .Lpl_unit
 mov eax,1
 leave_ret

mark_true:
 mov eax,1
 shlx eax,eax,edx
 test [rdi+TRUE+rsi*4],eax
 jnz .Lmt_yes
 test [rdi+FALSE+rsi*4],eax
 jnz .Lmt_no
 mov ecx,[rdi+rsi*4]
 test ecx,ecx
 jz .Lmt_empty
 dec ecx
 cmp ecx,edx
 sete al
 movzx eax,al
 ret
.Lmt_empty:
 test [rdi+M+rsi*4],eax
 jz .Lmt_no
 or [rdi+TRUE+rsi*4],eax
 jmp place
.Lmt_yes:
 mov eax,1
 ret
.Lmt_no:
 xor eax,eax
 ret

mark_false:
 mov eax,1
 shlx eax,eax,edx
 test [rdi+FALSE+rsi*4],eax
 jnz .Lmf_yes
 test [rdi+TRUE+rsi*4],eax
 jnz .Lmf_no
 cmp dword ptr [rdi+rsi*4],0
 jne .Lmf_yes
 or [rdi+FALSE+rsi*4],eax
 jmp clear_candidate
.Lmf_yes:
 mov eax,1
 ret
.Lmf_no:
 xor eax,eax
 ret

/* Initialize hypothesis using input candidate masks in Board.M, recomputing
 * legal candidates from placed digits. Union of three placed masks is the same
 * row/col/box exclusion as scanning the 27 cells. Build nine-bit unit maps.
 */
init_state:
 enter 16
 mov r12,rdi
 xor r13d,r13d
.Linit_placed:
 mov eax,[r12+r13*4]
 test eax,eax
 jz .Linit_pl_next
 dec eax
 lea ecx,[r13+r13*2]
 mov edx,[ids+rcx*4]
 bts [r12+PL+rdx*4],eax
 mov edx,[ids+rcx*4+4]
 bts [r12+PL+rdx*4],eax
 mov edx,[ids+rcx*4+8]
 bts [r12+PL+rdx*4],eax
.Linit_pl_next:
 inc r13d
 cmp r13d,81
 jb .Linit_placed
 xor r13d,r13d
.Linit_masks:
 cmp dword ptr [r12+r13*4],0
 je .Linit_unfilled
 mov dword ptr [r12+M+r13*4],0
 jmp .Linit_mask_next
.Linit_unfilled:
 lea r14d,[r13+r13*2]
 mov eax,[ids+r14*4]
 mov ecx,[r12+PL+rax*4]
 mov eax,[ids+r14*4+4]
 or ecx,[r12+PL+rax*4]
 mov eax,[ids+r14*4+8]
 or ecx,[r12+PL+rax*4]
 not ecx
 and [r12+M+r13*4],ecx
 mov r15d,[r12+M+r13*4]
 test r15d,r15d
 jz .Linit_bad
 blsr eax,r15d
 jnz .Linit_digit
 bts [r12+NS],r13d
 jmp .Linit_digit
.Linit_bad:
 mov byte ptr [r12+BAD],1
.Linit_digit:
 test r15d,r15d
 jz .Linit_mask_next
 tzcnt edx,r15d
 xor ebx,ebx
.Linit_unit:
 lea eax,[r14+rbx]
 mov ecx,[ids+rax*4]
 mov eax,[pos+rax*4]
 lea ecx,[rcx+rcx*8]
 add ecx,edx
 or [r12+UD+rcx*4],eax
 inc ebx
 cmp ebx,3
 jb .Linit_unit
 blsr r15d,r15d
 jmp .Linit_digit
.Linit_mask_next:
 inc r13d
 cmp r13d,81
 jb .Linit_masks
 # Seed hidden-single index and initial unit exhaustion.
 xor ecx,ecx
 xor edx,edx
.Linit_h_unit:
 mov r8d,[r12+PL+rcx*4]
 xor r9d,r9d
.Linit_h_digit:
 bt r8d,r9d
 jc .Linit_h_next
 mov eax,[r12+UD+rdx*4]
 test eax,eax
 jz .Linit_h_bad
 blsr eax,eax
 jnz .Linit_h_next
 bts [r12+HS],edx
 jmp .Linit_h_next
.Linit_h_bad:
 mov byte ptr [r12+BAD],1
.Linit_h_next:
 inc edx
 inc r9d
 cmp r9d,9
 jb .Linit_h_digit
 inc ecx
 cmp ecx,27
 jb .Linit_h_unit
 leave_ret

/* Monotone exhaustion is detected at each transition but consumed only
 * after the complete selected action, matching the reference.
 */
contradiction:
 movzx eax,byte ptr [rdi+BAD]
 ret

/* Propagation core: one level of nested static Nishio only. Each entry
 * increments shared finder budget, exactly before checking >6790.
 * Inputs: rdi=base board, esi=cell, edx=digit0, ecx=dynamic, r8=calls ptr.
 */
propagate:
 inc dword ptr [r8]
 cmp dword ptr [r8],6790
 jg .Lpr_aborted
 enter 3120
 lea r12,[rbp-STATE_SIZE]
 lea r13,[rbp-3072]          # Action, nonoverlapping state
 mov r14,r8
 mov r15d,ecx
 mov [rbp-3080],esi
 mov [rbp-3084],edx
 mov rax,0x09ec12ab3499dcaa
 mov [rbp-2440],rax          # stack state lower-bound canary
 mov [rbp-3112],rax          # action/control lower-bound canary
 mov rsi,rdi
 mov rdi,r12
 mov ecx,STATE_SIZE/8
 rep movsq
 lea rdi,[r12+TRUE]
 xor eax,eax
 mov ecx,648/8
 rep stosq
 mov esi,[rbp-3080]
 mov edx,[rbp-3084]
 mov rdi,r12
 call mark_true
 test eax,eax
 jz .Lpr_yes
 xor ebx,ebx
.Lpr_round:
 mov rdi,r12
 mov rsi,r13
 call naked_single
 test eax,eax
 jnz .Lpr_found
 mov rdi,r12
 mov rsi,r13
 call hidden_single
 test eax,eax
 jnz .Lpr_found
 mov rdi,r12
 mov rsi,r13
 call locked
 test eax,eax
 jnz .Lpr_found
 test r15d,r15d
 jz .Lpr_no
 mov rdi,r12
 mov rsi,r13
 mov edx,2
 call naked_subset
 test eax,eax
 jnz .Lpr_found
 mov rdi,r12
 mov rsi,r13
 mov edx,2
 call hidden_subset
 test eax,eax
 jnz .Lpr_found
 mov rdi,r12
 mov rsi,r13
 mov edx,3
 call naked_subset
 test eax,eax
 jnz .Lpr_found
 mov rdi,r12
 mov rsi,r13
 mov edx,3
 call hidden_subset
 test eax,eax
 jnz .Lpr_found
 mov rdi,r12
 mov rsi,r13
 mov edx,2
 call fish
 test eax,eax
 jnz .Lpr_found
 mov rdi,r12
 mov rsi,r13
 mov edx,3
 call fish
 test eax,eax
 jnz .Lpr_found
 mov rdi,r12
 mov rsi,r13
 mov rdx,r14
 call nested
 test eax,eax
 jz .Lpr_no
.Lpr_found:
 mov dword ptr [rbp-3088],0
.Lpr_apply:
 mov eax,[rbp-3088]
 cmp eax,[r13+4]
 jae .Lpr_check
 mov esi,[r13+rax*4+8]
 mov edx,esi
 and edx,15
 shr esi,4
 mov rdi,r12
 cmp dword ptr [r13],0
 je .Lpr_false
 call mark_true
 jmp .Lpr_applied
.Lpr_false:
 call mark_false
.Lpr_applied:
 test eax,eax
 jz .Lpr_yes
 inc dword ptr [rbp-3088]
 jmp .Lpr_apply
.Lpr_check:
 mov rdi,r12
 call contradiction
 test eax,eax
 jnz .Lpr_yes
 inc ebx
 cmp ebx,200
 jb .Lpr_round
.Lpr_no:
 xor eax,eax
 jmp .Lpr_check_canary
.Lpr_yes:
 mov eax,1
.Lpr_check_canary:
 mov rdx,0x09ec12ab3499dcaa
 cmp [rbp-2440],rdx
 jne .Lbad_canary
 cmp [rbp-3112],rdx
 jne .Lbad_canary
 leave_ret
.Lpr_aborted:
 xor eax,eax
 ret
.Lbad_canary:
 ud2

/* Stable MRV via candidate-count buckets, then row-major cell, digit ascending.
 * rdi=s rsi=a rdx=shared calls. No recursive dynamic call.
 */
nested:
 enter 32
 mov r12,rdi
 mov r13,rsi
 mov r14,rdx
 mov qword ptr [r13],0
 cmp dword ptr [r14],6790
 ja .Lnest_no
 mov r15d,1
.Lnest_bucket:
 xor ebx,ebx
.Lnest_cell:
 mov eax,[r12+M+rbx*4]
 popcnt ecx,eax
 cmp ecx,r15d
 jne .Lnest_cell_next
 mov [rbp-4],eax
.Lnest_digit:
 cmp dword ptr [r14],6790
 ja .Lnest_no
 cmp dword ptr [rbp-4],0
 je .Lnest_cell_next
 tzcnt edx,[rbp-4]
 mov [rbp-8],edx
 mov eax,[rbp-4]
 blsr eax,eax
 mov [rbp-4],eax
 mov rdi,r12
 mov esi,ebx
 xor ecx,ecx
 mov r8,r14
 call propagate
 test eax,eax
 jnz .Lnest_yes
 jmp .Lnest_digit
.Lnest_cell_next:
 inc ebx
 cmp ebx,81
 jb .Lnest_cell
 inc r15d
 cmp r15d,9
 jbe .Lnest_bucket
.Lnest_no:
 xor eax,eax
 leave_ret
.Lnest_yes:
 mov eax,ebx
 shl eax,4
 or eax,[rbp-8]
 mov [r13+8],eax
 mov dword ptr [r13+4],1
 mov eax,1
 leave_ret

/* Outermost Dynamic Nishio: row-major candidate tests. Continue original
 * budget-aborted calls until all candidate seeds are visited if no hit.
 */
dynamic_nishio:
 enter 32
 mov r12,rdi
 mov r13,rsi
 mov r14,rdx
 mov dword ptr [r14],0
 mov qword ptr [r13],0
 xor ebx,ebx
.Ldn_cell:
 mov eax,[r12+M+rbx*4]
 mov [rbp-4],eax
.Ldn_digit:
 cmp dword ptr [rbp-4],0
 je .Ldn_next
 tzcnt edx,[rbp-4]
 mov [rbp-8],edx
 mov eax,[rbp-4]
 blsr eax,eax
 mov [rbp-4],eax
 mov rdi,r12
 mov esi,ebx
 mov ecx,1
 mov r8,r14
 call propagate
 test eax,eax
 jnz .Ldn_yes
 jmp .Ldn_digit
.Ldn_next:
 inc ebx
 cmp ebx,81
 jb .Ldn_cell
 xor eax,eax
 leave_ret
.Ldn_yes:
 mov eax,ebx
 shl eax,4
 or eax,[rbp-8]
 mov [r13+8],eax
 mov dword ptr [r13+4],1
 mov eax,1
 leave_ret

/* Result ABI mirrors wrapper.c. Real state maintains the same masks and
 * position tables, and is modified only by one DFC elimination per step until
 * every unsolved cell is a Naked Single. Then fill row-major one at a time.
 * Copy each after-state into in-memory trace before timer returns.
 */
.globl asm_solve
.type asm_solve,@function
asm_solve:
 enter 3120
 mov r12,rdi                # result
 lea r13,[rbp-STATE_SIZE]   # real state
 lea r14,[rbp-3072]         # action
 mov rbx,rsi                # puzzle input
 mov qword ptr [r12],0
 mov qword ptr [r12+8],0
 mov qword ptr [r12+16],0
 mov rax,0x09ec12ab3499dcaa
 mov [rbp-2440],rax
 mov [rbp-3112],rax
 mov rdi,r13
 xor eax,eax
 mov ecx,STATE_SIZE/8
 rep stosq
 xor ecx,ecx
.Lsolve_parse:
 movzx eax,byte ptr [rbx+rcx]
 sub eax,48
 mov [r13+rcx*4],eax
 test eax,eax
 jnz .Lsolve_parse_next
 mov dword ptr [r13+M+rcx*4],511
.Lsolve_parse_next:
 inc ecx
 cmp ecx,81
 jb .Lsolve_parse
 mov rdi,r13
 call init_state
 xor r15d,r15d               # finishing flag
.Lsolve_step:
 cmp dword ptr [r12],800
 jae .Lsolve_done
 xor ecx,ecx
 xor edx,edx                 # whether any blank remains
 mov r8d,1                   # all singles?
.Lsolve_check:
 cmp dword ptr [r13+rcx*4],0
 jne .Lsolve_next
 mov edx,1
 popcnt eax,[r13+M+rcx*4]
 cmp eax,1
 je .Lsolve_next
 xor r8d,r8d
.Lsolve_next:
 inc ecx
 cmp ecx,81
 jb .Lsolve_check
 test edx,edx
 jz .Lsolve_success
 or r15d,r8d
 mov dword ptr [rbp-3080],0    # calls
 mov rdi,r13
 mov rsi,r14
 test r15d,r15d
 jnz .Lsolve_naked
 lea rdx,[rbp-3080]
 call dynamic_nishio
 jmp .Lsolve_found
.Lsolve_naked:
 call naked_single
.Lsolve_found:
 test eax,eax
 jz .Lsolve_done
 mov eax,[rbp-3080]
 add [r12+12],eax
 cmp eax,[r12+16]
 jbe .Lsolve_peak
 mov [r12+16],eax
.Lsolve_peak:
 cmp dword ptr [r14+4],1
 jne .Lsolve_done
 mov esi,[r14+8]
 mov edx,esi
 and edx,15
 shr esi,4
 mov [rbp-3084],esi
 mov [rbp-3088],edx
 mov rdi,r13
 cmp dword ptr [r13+rsi*4],0
 jne .Lsolve_done
 bt [r13+M+rsi*4],edx
 jnc .Lsolve_done
 cmp dword ptr [r14],0
 jz .Lsolve_erase
 popcnt eax,[r13+M+rsi*4]
 cmp eax,1
 jne .Lsolve_done
 call place
 inc dword ptr [r12+8]
 jmp .Lsolve_trace
.Lsolve_erase:
 call clear_candidate
 inc dword ptr [r12+4]
.Lsolve_trace:
 imul eax,[r12],668
 lea rdi,[r12+rax+672]
 inc dword ptr [r12]
 mov eax,[r12]
 mov [rdi],eax
 mov eax,[r14]
 mov [rdi+4],eax
 mov eax,[rbp-3084]
 mov [rdi+8],eax
 mov eax,[rbp-3088]
 inc eax
 mov [rdi+12],eax
 mov eax,[rbp-3080]
 mov [rdi+16],eax
 add rdi,20
 mov rsi,r13
 mov ecx,BOARD_SIZE/8
 rep movsq
 jmp .Lsolve_step
.Lsolve_success:
 mov dword ptr [r12+20],1
.Lsolve_done:
 lea rdi,[r12+24]
 mov rsi,r13
 mov ecx,BOARD_SIZE/8
 rep movsq
 mov rdx,0x09ec12ab3499dcaa
 cmp [rbp-2440],rdx
 jne .Lbad_canary
 cmp [rbp-3112],rdx
 jne .Lbad_canary
 leave_ret
.size asm_solve,.-asm_solve
/* Optional external ABI test: verify all SysV callee-saved GPRs and stack
 * pointer across a real full solve. Probe is not used in final measurements.
 */
.globl asm_probe
.type asm_probe,@function
asm_probe:
 push rbp
 push rbx
 push r12
 push r13
 push r14
 push r15
 sub rsp,8
 mov [rsp],rsp
 mov rbp,0x1122334455667788
 mov rbx,0x2233445566778899
 mov r12,0x33445566778899aa
 mov r13,0x445566778899aabb
 mov r14,0x5566778899aabbcc
 mov r15,0x66778899aabbccdd
 call asm_solve
 cmp [rsp],rsp
 jne .Labi_fail
 mov rax,0x1122334455667788
 cmp rbp,rax
 jne .Labi_fail
 mov rax,0x2233445566778899
 cmp rbx,rax
 jne .Labi_fail
 mov rax,0x33445566778899aa
 cmp r12,rax
 jne .Labi_fail
 mov rax,0x445566778899aabb
 cmp r13,rax
 jne .Labi_fail
 mov rax,0x5566778899aabbcc
 cmp r14,rax
 jne .Labi_fail
 mov rax,0x66778899aabbccdd
 cmp r15,rax
 jne .Labi_fail
 mov eax,1
 jmp .Labi_return
.Labi_fail:
 xor eax,eax
.Labi_return:
 add rsp,8
 pop r15
 pop r14
 pop r13
 pop r12
 pop rbx
 pop rbp
 ret
.size asm_probe,.-asm_probe
.section .note.GNU-stack,"",@progbits
