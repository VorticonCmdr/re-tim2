#include "behave.h"

signed char anchor_y_22[] = {5, 5, 7, 10, 14};

/* 2354:29D4 | Type 22 */
int collide_22(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L2a32
    asm les bx,dword ptr p
    asm mov cx,es:[bx+P_EDGE]
    asm les bx,dword ptr local[0]
    asm test byte ptr es:[bx+P_FLAGS2],0x10
    asm jz L2a1e
    asm mov bx,word ptr [part_types+44]
    asm mov ax,[bx+0x22]
    _AX -= _CX;
    asm add ax,0xfffe
    _CX = _AX;
    _AX |= _AX;
    asm jnl L2a1e
    asm add cx,[bx+0x22]
L2a1e:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_IMPACT_ANGLE],0x0
    asm jnz L2a32
    asm les bx,dword ptr local[0]
    asm mov word ptr es:[bx+P_STATE],0x1
L2a32:
    asm mov ax,0x1
    return _AX;
}

/* 2354:2A37 | Type 22 */
void reset_22(PartPtr p)
{
    int local[1];
    _SI = _SI;  /* Preserve the original SI save and restore. */
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz L2a4e
    asm mov ax,0x1
    asm jmp L2a50
L2a4e:
    _AX ^= _AX;
L2a50:
    asm mov word ptr local[0],ax
    _AX += _AX;
    asm mov bx,word ptr [part_types+44]
    asm add ax,[bx+0x46]
    _BX = _AX;
    asm mov ax,[bx]
    asm les bx,dword ptr p
    asm mov es:[bx+P_STORAGE],ax
    asm mov ax,es:[bx+P_FRAME]
    _DI = _AX;
    asm cmp ax,0x4
    asm jng L2a76
    asm mov di,0x4
L2a76:
    asm les bx,dword ptr p
    asm mov byte ptr es:[bx+P_ANCHOR],0x12
    asm mov al,byte ptr [anchor_y_22+di]
    asm mov es:[bx+P_ANCHOR_Y],al
    asm push word ptr p[2]
    asm push bx
    CALL(vertex_angles);
    asm add sp,0x4
}

/* 2354:2A96 | Type 22 */
void update_22(PartPtr p)
{
    PartPtr other;
    if (p->state) {
        p->frame++;
        if (frame_end(part_anims[22], p->frame) == -1) {
            p->frame--;
            if (p->state != 2) {
                p->state = 2;
                other = p->connection.links[1];
                other->state = 1;
            }
        } else {
            reset_22(p);
            finish_part(p);
        }
    }
}

/* 2354:2B06 | Type 22 */
void pull_22(PartPtr p, PartPtr other, int slot, int direction, int distance, long force)
{
    asm mov dx,word ptr [bp+0x10]
    asm les bx,dword ptr [bp+0xa]
    asm mov si,es:[bx+P_ROPE]
    asm cmp dx,0x1
    asm jnz L2b20
    asm inc word ptr [si+0x18]
    _AX ^= _AX;
    asm jmp L2b5b
L2b20:
    asm and dx,0x8006
    _AX = _DX;
    asm and ax,0x7fff
    _CX = _AX;
    asm cmp cx,0x2
    asm jz L2b3f
    asm cmp cx,0x4
    asm jnz L2b44
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_FRAME],0x0
    asm jz L2b44
L2b3f:
    asm mov ax,0x1
    asm jmp L2b5b
L2b44:
    asm cmp dx,0x4
    asm jnz L2b59
    asm les bx,dword ptr [bp+0xa]
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L2b59
    asm mov word ptr es:[bx+P_STATE],0x1
L2b59:
    _AX ^= _AX;
L2b5b:;
}
