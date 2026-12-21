#include "behave.h"
#include "gameheap.h"

/* 2354:A074 | Type 97 */
int collide_97(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm mov dx,es:[bx+P_NEIGHBOR_HI]
    asm mov ax,es:[bx+P_NEIGHBOR]
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    asm mov si,es:[bx+P_EDGE]
    _SI |= _SI;
    asm jz La09d
    asm cmp si,0x4
    asm jnz La0dc
La09d:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_WIDTH]
    asm cmp ax,es:[bx+P_HEIGHT]
    asm jng La0b7
    _SI |= _SI;
    asm jnz La0b2
    _DI ^= _DI;
    asm jmp La0c3
La0b2:
    asm mov di,0x1
    asm jmp La0c3
La0b7:
    _SI |= _SI;
    asm jnz La0c0
    asm mov di,0x2
    asm jmp La0c3
La0c0:
    asm mov di,0x3
La0c3:
    asm push di
    asm push word ptr local[2]
    asm push word ptr local[0]
    asm push word ptr p[2]
    asm push word ptr p
    CALL(enter_pipe);
    asm add sp,0xa
    _AX ^= _AX;
    asm jmp La0df
La0dc:
    asm mov ax,0x1
La0df:;
    return _AX;
}

/* 2354:A0E3 | Type 97 */
void reset_97(PartPtr p)
{
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STORAGE],0x0
    asm jnz La109
    asm push 0x6
    asm push word ptr es:[bx+P_VERTEX_COUNT]
    CALL(game_calloc);
    asm add sp,0x4
    asm les bx,dword ptr p
    asm mov es:[bx+P_STORAGE],ax
La109:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STORAGE],0x0
    asm jnz La117
    asm jmp La1c3
La117:
    asm mov si,es:[bx+P_STORAGE]
    asm mov ax,es:[bx+P_WIDTH]
    asm cmp ax,es:[bx+P_HEIGHT]
    asm jng La16d
    asm mov ax,0x20
    asm mov [si+0x6],ax
    asm mov [si],ax
    _AX ^= _AX;
    asm mov [si+0x2a],ax
    asm mov [si+0xc],ax
    asm mov ax,es:[bx+P_WIDTH]
    asm dec ax
    asm mov [si+0x24],ax
    asm mov [si+0x12],ax
    asm mov ax,es:[bx+P_WIDTH]
    asm add ax,0xffdf
    asm mov [si+0x1e],ax
    asm mov [si+0x18],ax
    asm mov ax,0x25
    asm mov [si+0x2c],ax
    asm mov [si+0x26],ax
    asm mov [si+0x20],ax
    asm mov [si+0x2],ax
    _AX ^= _AX;
    asm mov [si+0x1a],ax
    asm mov [si+0x14],ax
    asm mov [si+0xe],ax
    asm mov [si+0x8],ax
    asm jmp La1b5
La16d:
    _AX ^= _AX;
    asm mov [si+0x2a],ax
    asm mov [si+0x24],ax
    asm mov [si+0x1e],ax
    asm mov [si],ax
    asm mov ax,0x25
    asm mov [si+0x18],ax
    asm mov [si+0x12],ax
    asm mov [si+0xc],ax
    asm mov [si+0x6],ax
    asm mov ax,0x20
    asm mov [si+0x8],ax
    asm mov [si+0x2],ax
    _AX ^= _AX;
    asm mov [si+0x2c],ax
    asm mov [si+0xe],ax
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_HEIGHT]
    asm dec ax
    asm mov [si+0x26],ax
    asm mov [si+0x14],ax
    asm mov ax,es:[bx+P_HEIGHT]
    asm add ax,0xffdf
    asm mov [si+0x20],ax
    asm mov [si+0x1a],ax
La1b5:
    asm push word ptr p[2]
    asm push word ptr p
    CALL(vertex_angles);
    asm add sp,0x4
La1c3:;
}

/* 2354:A1C6 | Type 97 */
void resize_97(PartPtr p)
{
    switch (tool) {
    case 0x8003: case 0x8004:
        p->default_size.x = p->default_size.x / 16 * 16;
        p->default_size.y = 38;
        break;
    case 0x8005: case 0x8006:
        p->default_size.x = 38;
        p->default_size.y = p->default_size.y / 16 * 16;
        break;
    }
    p->size.x = p->default_size.x;
    p->size.y = p->default_size.y;
    reset_97(p);
}
