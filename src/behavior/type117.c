#include "behave.h"

unsigned angles_117[] = {0, 0x2000, 0x4000, 0x6000, 0x8000, 0xa000, 0xc000, 0xe000};
Point inner_117[] = {{69,38}, {60,58}, {39,60}, {19,58}, {10,38}, {19,18}, {39,10}, {60,18}};
Point outer_117[] = {{97,38}, {81,79}, {39,96}, {-2,79}, {-20,38}, {-2,-3}, {39,-20}, {81,-3}};
unsigned directions_117[] = {0xc000, 0xe000, 0, 0x2000, 0x4000, 0x6000, 0x8000, 0xa000};

void helper_aec5(PartPtr p, int arg1, int arg2, int arg3);

/* 2354:AC0F | Type 117 */
int collide_117(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm mov bx,0x7
    asm cwd
    asm idiv bx
    _DX |= _DX;
    asm jz Lac4b
    asm mov bx,word ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm mov bx,0x7
    asm cwd
    asm idiv bx
    asm cmp dx,0x6
    asm jnz Lac80
Lac4b:
    asm les bx,dword ptr p
    asm mov cx,es:[bx+P_IMPACT_ANGLE]
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_FRAME]
    asm mov bx,0x7
    asm cwd
    asm idiv bx
    _AX += _AX;
    _BX = _AX;
    asm add cx,word ptr [angles_117+bx]
    asm test ch,0x80
    asm jnz Lac80
    asm mov bx,word ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x1
    asm mov ax,es:[bx+P_SAVED_FRAME]
    asm inc ax
    asm mov es:[bx+P_FRAME],ax
Lac80:
    asm mov ax,0x1
    return _AX;
}

/* 2354:AC85 | Type 117 */
void reset_117(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov bx,0x7
    asm cwd
    asm idiv bx
    _AX += _AX;
    asm mov bx,word ptr [part_types+234]
    asm add ax,[bx+0x46]
    _BX = _AX;
    asm mov ax,[bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:ACB8 | Type 117 */
void update_117(PartPtr p)
{
    int local[46];
    asm mov si,offset inner_117
    asm lea di,local[32]
    asm push ss
    asm pop es
    asm mov cx,0x10
    asm rep movsw
    asm mov si,offset outer_117
    asm lea di,local[0]
    asm mov cx,0x10
    asm rep movsw
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz Lace5
    asm jmp Lae65
Lace5:
    asm mov ax,es:[bx+P_FRAME]
    asm mov bx,0x7
    asm cwd
    asm idiv bx
    asm cmp dx,0x6
    asm jnz Lacf7
    asm jmp Lae5c
Lacf7:
    asm mov bx,word ptr p
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    asm mov bx,0x7
    asm cwd
    asm idiv bx
    asm cmp dx,0x3
    asm jz Lad10
    asm jmp Lae4c
Lad10:
    asm mov bx,word ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov bx,0x7
    asm cwd
    asm idiv bx
    asm mov word ptr local[78],ax
    asm mov bx,word ptr local[78]
    asm shl bx,0x2
    asm lea ax,local[32]
    _BX += _AX;
    asm mov ax,[bx]
    asm mov bx,word ptr p
    asm add ax,es:[bx+P_X]
    asm mov word ptr local[88],ax
    asm mov bx,word ptr local[78]
    asm shl bx,0x2
    asm lea ax,local[34]
    _BX += _AX;
    asm mov ax,[bx]
    asm mov bx,word ptr p
    asm add ax,es:[bx+P_Y]
    asm mov word ptr local[90],ax
    asm mov dx,word ptr [head_b+2]
    asm mov ax,word ptr [head_b]
    asm jmp Lae3b
Lad58:
    asm les bx,dword ptr local[80]
    asm test byte ptr es:[bx+P_FLAGS2_HI],0x20
    asm jz Lad65
    asm jmp Lae31
Lad65:
    asm mov bx,word ptr local[78]
    asm shl bx,0x2
    asm lea ax,local[0]
    _BX += _AX;
    asm mov ax,[bx]
    asm les bx,dword ptr p
    asm add ax,es:[bx+P_X]
    asm mov word ptr local[84],ax
    asm mov bx,word ptr local[78]
    asm shl bx,0x2
    asm lea ax,local[2]
    _BX += _AX;
    asm mov ax,[bx]
    asm mov bx,word ptr p
    asm add ax,es:[bx+P_Y]
    asm mov word ptr local[86],ax
    asm lea ax,local[84]
    asm push ax
    asm lea ax,local[88]
    asm push ax
    asm push word ptr local[82]
    asm push word ptr local[80]
    asm mov bx,word ptr local[78]
    _BX += _BX;
    asm push word ptr [directions_117+bx]
    CALL(helper_aec5);
    asm add sp,0xa
    _AX |= _AX;
    asm jz Lae31
    asm les bx,dword ptr local[80]
    asm mov ax,es:[bx+P_X]
    asm mov dx,es:[bx+P_WIDTH]
    asm sar dx,1
    _AX += _DX;
    asm mov word ptr local[76],ax
    asm mov ax,es:[bx+P_Y]
    asm mov dx,es:[bx+P_HEIGHT]
    asm sar dx,1
    _AX += _DX;
    asm mov word ptr local[74],ax
    asm mov ax,word ptr local[84]
    asm sub ax,word ptr local[76]
    asm cwd
    asm mov word ptr local[70],dx
    asm mov word ptr local[68],ax
    asm mov ax,word ptr local[74]
    asm sub ax,word ptr local[86]
    asm cwd
    asm mov word ptr local[66],dx
    asm mov word ptr local[64],ax
    asm push dx
    asm push ax
    asm push word ptr local[70]
    asm push word ptr local[68]
    CALL(vector_angle);
    asm add sp,0x8
    asm mov word ptr local[72],ax
    asm push 0x1c00
    asm push ax
    asm push word ptr local[82]
    asm push word ptr local[80]
    CALL(set_velocity);
    asm add sp,0x8
    asm les bx,dword ptr local[80]
    asm cmp word ptr es:[bx+P_TYPE],0x36
    asm jnz Lae31
    asm mov ax,es:[bx+P_FRAME]
    asm cmp ax,word ptr [part_frames+48]
    asm jnl Lae31
    asm mov ax,word ptr [part_frames+48]
    asm mov es:[bx+P_FRAME],ax
Lae31:
    asm les bx,dword ptr local[80]
    asm mov dx,es:[bx+P_NEXT_HI]
    asm mov ax,es:[bx]
Lae3b:
    asm mov word ptr local[82],dx
    asm mov word ptr local[80],ax
    asm mov ax,word ptr local[80]
    asm or ax,word ptr local[82]
    asm jz Lae4c
    asm jmp Lad58
Lae4c:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(finish_part);
    asm add sp,0x4
    asm jmp Lae65
Lae5c:
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x0
Lae65:;
}

/* 2354:AE69 | Type 117 */
void flip_117(PartPtr p, int direction)
{
    asm cmp word ptr [bp+0xa],0xf
    asm jnz Lae87
    asm les bx,dword ptr p
    asm add word ptr es:[bx+P_FRAME],0x7
    asm cmp word ptr es:[bx+P_FRAME],0x38
    asm jnz Lae87
    asm mov word ptr es:[bx+P_FRAME],0x0
Lae87:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    asm mov es:[bx+P_SAVED_FRAME],ax
    asm push word ptr p[2]
    asm push bx
    CALL(reset_117);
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

/* 2354:AEC5 */
void helper_aec5(PartPtr p, int arg1, int arg2, int arg3)
{
    int local[21];
    asm mov si,word ptr [bp+0xe]
    asm les bx,dword ptr p[2]
    asm mov ax,es:[bx+P_X]
    asm mov word ptr local[24],ax
    asm mov ax,es:[bx+P_Y]
    asm mov word ptr local[22],ax
    asm mov word ptr local[38],0x1
    asm mov ax,es:[bx+P_STORAGE]
    _DI = _AX;
    _AX |= _AX;
    asm jz Laf1a
    asm mov ax,[di]
    asm add ax,word ptr local[24]
    asm mov word ptr local[36],ax
    asm mov word ptr local[32],ax
    asm mov ax,[di+0x2]
    asm add ax,word ptr local[22]
    asm mov word ptr local[30],ax
    asm mov word ptr local[26],ax
    asm mov ax,[di+0x6]
    asm add ax,word ptr local[24]
    asm mov word ptr local[34],ax
    asm mov ax,[di+0x8]
    asm add ax,word ptr local[22]
    asm mov word ptr local[28],ax
Laf1a:
    asm mov word ptr local[40],0x0
    asm jmp Lb02b
Laf22:
    asm mov ax,[di+0x4]
    asm add ax,word ptr p
    asm add ax,0x4000
    asm mov word ptr local[20],ax
    asm test byte ptr local[21],0x80
    asm jz Laf37
    asm jmp Lafde
Laf37:
    asm cmp word ptr local[20],0x0
    asm jnz Laf40
    asm jmp Lafde
Laf40:
    asm mov ax,word ptr local[36]
    asm sub ax,word ptr local[36]
    asm mov word ptr local[8],ax
    asm mov ax,word ptr local[30]
    asm sub ax,word ptr local[30]
    asm mov word ptr local[10],ax
    asm mov ax,word ptr local[34]
    asm sub ax,word ptr local[36]
    asm mov word ptr local[12],ax
    asm mov ax,word ptr local[28]
    asm sub ax,word ptr local[30]
    asm mov word ptr local[14],ax
    asm mov bx,word ptr [bp+0xc]
    asm mov ax,[bx]
    asm sub ax,word ptr local[36]
    asm mov word ptr local[0],ax
    asm mov ax,[bx+0x2]
    asm sub ax,word ptr local[30]
    asm mov word ptr local[2],ax
    asm mov ax,[si]
    asm sub ax,word ptr local[36]
    asm mov word ptr local[4],ax
    asm mov ax,[si+0x2]
    asm sub ax,word ptr local[30]
    asm mov word ptr local[6],ax
    asm lea ax,local[16]
    asm push ax
    asm lea ax,local[0]
    asm push ax
    asm lea ax,local[8]
    asm push ax
    CALL(intersect_edges);
    asm add sp,0x6
    _AX |= _AX;
    asm jz Lafde
    asm mov ax,word ptr local[36]
    asm add word ptr local[16],ax
    asm mov ax,word ptr local[30]
    asm add word ptr local[18],ax
    asm mov ax,[si]
    asm cmp ax,word ptr local[16]
    asm jnz Lafbc
    asm mov ax,[si+0x2]
    asm cmp ax,word ptr local[18]
    asm jz Lafde
Lafbc:
    asm mov bx,word ptr [bp+0xc]
    asm mov ax,[bx]
    asm cmp ax,word ptr local[16]
    asm jnz Lafce
    asm mov ax,[bx+0x2]
    asm cmp ax,word ptr local[18]
    asm jz Lafde
Lafce:
    asm mov ax,word ptr local[16]
    asm mov [si],ax
    asm mov ax,word ptr local[18]
    asm mov [si+0x2],ax
    asm mov word ptr local[40],0x1
Lafde:
    asm inc word ptr local[38]
    asm les bx,dword ptr p[2]
    asm mov ax,es:[bx+P_VERTEX_COUNT]
    asm cmp ax,word ptr local[38]
    asm jnl Laff2
    _DI ^= _DI;
    asm jmp Lb02b
Laff2:
    asm add di,0x6
    asm mov ax,word ptr local[34]
    asm mov word ptr local[36],ax
    asm mov ax,word ptr local[28]
    asm mov word ptr local[30],ax
    asm les bx,dword ptr p[2]
    asm mov ax,es:[bx+P_VERTEX_COUNT]
    asm cmp ax,word ptr local[38]
    asm jnz Lb019
    asm mov ax,word ptr local[32]
    asm mov word ptr local[34],ax
    asm mov ax,word ptr local[26]
    asm jmp Lb028
Lb019:
    asm mov ax,[di+0x6]
    asm add ax,word ptr local[24]
    asm mov word ptr local[34],ax
    asm mov ax,[di+0x8]
    asm add ax,word ptr local[22]
Lb028:
    asm mov word ptr local[28],ax
Lb02b:
    _DI |= _DI;
    asm jz Lb032
    asm jmp Laf22
Lb032:
    asm mov ax,word ptr local[40]
}
