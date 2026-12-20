#include "behave.h"

int sequences_18[][6] = {
    {1,4,7,34,41,47}, {29,30,31,39,44,51}, {3,6,9,40,46,52}
};
Anchor anchors_18[] = {{36,18}, {43,14}, {12,47}, {64,18}, {58,14}, {83,48}};
Point origins_18[] = {{98,8}, {114,34}, {81,-25}, {-18,8}, {-26,34}, {6,-25}};
Point velocities_18[] = {
    {0x2400,0x1000}, {0x3000,0x400}, {0xc00,0x2000},
    {-0x2400,0x1000}, {-0x3000,0x400}, {-0xc00,0x2000}
};
Point offsets_18[] = {{18,8}, {24,2}, {6,16}, {-18,8}, {-24,2}, {-6,16}};

/* 2354:2198 | Type 18 */
void reset_18(PartPtr p)
{
    asm cmp word ptr [behavior_state+74],0x0
    asm jnz L2202
    _SI ^= _SI;
    asm jmp L21fd
L21a8:
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_18+bx]
    asm push word ptr [part_anims+36]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+62+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_18+12+bx]
    asm push word ptr [part_anims+36]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+74+bx],ax
    _BX = _SI;
    _BX += _BX;
    asm push word ptr [sequences_18+24+bx]
    asm push word ptr [part_anims+36]
    CALL(anim_start);
    asm add sp,0x4
    _BX = _SI;
    _BX += _BX;
    asm mov word ptr [behavior_state+86+bx],ax
    asm inc si
L21fd:
    asm cmp si,0x6
    asm jl L21a8
L2202:
    _SI ^= _SI;
    asm jmp L221a
L2206:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+62+bx]
    asm jnz L2219
    _DI = _SI;
L2219:
    asm inc si
L221a:
    asm cmp si,0x6
    asm jl L2206
    _AX = _DI;
    _AX += _AX;
    asm mov bx,word ptr [part_types+36]
    asm add ax,[bx+0x46]
    _BX = _AX;
    asm mov ax,[bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_STORAGE],ax
    _BX = _DI;
    _BX += _BX;
    asm mov al,byte ptr [anchors_18+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_CONTACT],al
    _BX = _DI;
    _BX += _BX;
    asm mov al,byte ptr [anchors_18+1+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_CONTACT_Y],al
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:2266 | Type 18 */
void update_18(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L2286
    asm cmp word ptr es:[bx+P_SPAN_B],0x14
    asm jng L2286
    asm mov word ptr es:[bx+P_STATE],0x1
L2286:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L2293
    asm jmp L2401
L2293:
    _SI ^= _SI;
    asm jmp L22ac
L2297:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_SAVED_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+62+bx]
    asm jnz L22ab
    _DI = _SI;
L22ab:
    asm inc si
L22ac:
    asm cmp si,0x6
    asm jl L2297
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+86+bx]
    asm jnz L22c5
    asm jmp L2401
L22c5:
    asm mov bx,word ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm push word ptr p[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _DI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+74+bx]
    asm jz L22ec
    asm jmp L2401
L22ec:
    asm push 0x2b
    CALL(reuse_part);
    asm add sp,0x2
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jnz L2303
    asm jmp L2401
L2303:
    asm push 0x0
    asm push offset head_b
    asm push word ptr local[2]
    asm push word ptr local[0]
    CALL(insert_part);
    asm les bx,dword ptr local[0]
    CURRENT->flags |= 0x10;
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_X]
    _BX = _DI;
    asm shl bx,0x2
    asm add ax,word ptr [origins_18+bx]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_X],ax
    asm mov ax,es:[bx+P_X]
    _BX = _DI;
    asm shl bx,0x2
    asm sub ax,word ptr [offsets_18+bx]
    asm mov bx,word ptr local[0]
    asm mov es:[bx+P_OLD_X],ax
    asm mov es:[bx+P_PREV_X],ax
    _BX = _DI;
    asm shl bx,0x2
    asm mov ax,word ptr [velocities_18+bx]
    asm mov bx,word ptr local[0]
    asm mov es:[bx+P_VX],ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_Y]
    _BX = _DI;
    asm shl bx,0x2
    asm add ax,word ptr [origins_18+2+bx]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_Y],ax
    asm mov ax,es:[bx+P_Y]
    _BX = _DI;
    asm shl bx,0x2
    asm add ax,word ptr [offsets_18+2+bx]
    asm mov bx,word ptr local[0]
    asm mov es:[bx+P_OLD_Y],ax
    asm mov es:[bx+P_PREV_Y],ax
    _BX = _DI;
    asm shl bx,0x2
    _AX ^= _AX;
    asm sub ax,word ptr [velocities_18+2+bx]
    asm mov bx,word ptr local[0]
    asm mov es:[bx+P_VY],ax
    asm push word ptr local[2]
    asm push bx
    CALL(limit_velocity);
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_X]
    asm cwd
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov dx,es:[bx+P_FIXED_X_HI]
    asm mov ax,es:[bx+P_FIXED_X]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_FIXED_X_HI],dx
    asm mov es:[bx+P_FIXED_X],ax
    asm mov ax,es:[bx+P_Y]
    asm cwd
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm mov dx,es:[bx+P_FIXED_Y_HI]
    asm mov ax,es:[bx+P_FIXED_Y]
    asm mov cl,0x9
    CALL(shift_left_long);
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_FIXED_Y_HI],dx
    asm mov es:[bx+P_FIXED_Y],ax
    asm push word ptr local[2]
    asm push bx
    CALL(finish_part);
    asm add sp,0x10
L2401:;
}

/* 2354:2405 | Type 18 */
void flip_18(PartPtr p, int direction)
{
    asm cmp word ptr [bp+0xa],0xf
    asm jnz L2472
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+62]
    asm jnz L2420
    asm mov ax,word ptr [behavior_state+64]
    asm jmp L246e
L2420:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+64]
    asm jnz L2432
    asm mov ax,word ptr [behavior_state+70]
    asm jmp L246e
L2432:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+66]
    asm jnz L2444
    asm mov ax,word ptr [behavior_state+62]
    asm jmp L246e
L2444:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+68]
    asm jnz L2456
    asm mov ax,word ptr [behavior_state+72]
    asm jmp L246e
L2456:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [behavior_state+70]
    asm jnz L2468
    asm mov ax,word ptr [behavior_state+68]
    asm jmp L246e
L2468:
    asm les bx,dword ptr p
    asm mov ax,word ptr [behavior_state+66]
L246e:
    asm mov es:[bx+P_FRAME],ax
L2472:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov es:[bx+P_SAVED_FRAME],ax
    asm push word ptr p[2]
    asm push bx
    CALL(reset_18);
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm push 0x3
    asm push word ptr p[2]
    asm push word ptr p
    CALL(mark_part);
    asm push 0x2
    asm push word ptr p[2]
    asm push word ptr p
    CALL(flag_part);
    asm add sp,0x14
}
