#include "behave.h"

/* 2354:9FCD | Type 96 */
void reset_96(PartPtr p)
{
    p->storage = part_types[96]->shared_storage[0];
    vertex_angles(p);
    p->frame %= 7;
    if (p->connection.paths.sockets[0]) p->frame += 7;
    if (p->connection.paths.sockets[1]) p->frame += 14;
}

/* 2354:A026 | Type 96 */
void update_96(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    CURRENT->flags2 |= 0x40;
    asm mov cx,0x4
    asm jmp La064
La039:
    _AX = _CX;
    asm shl ax,0x2
    asm les bx,dword ptr p
    _BX += _AX;
    asm mov dx,es:[bx+P_LINK_HI]
    asm mov ax,es:[bx+P_LINK]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jz La063
    asm mov bx,word ptr p
    asm mov ax,es:[bx+P_STATE]
    asm les bx,dword ptr local[0]
    asm mov es:[bx+P_STATE],ax
La063:
    asm inc cx
La064:
    asm cmp cx,0x6
    asm jl La039
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x0
}
