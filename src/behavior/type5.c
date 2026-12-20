#include "behave.h"
#include "gameheap.h"

Point hubs_5[] = {{16,8}, {23,9}, {32,9}, {41,8}, {47,9}};
int radii_5[] = {7, 6, 6, 7, 6};

void reset_5(PartPtr p);

/* 2354:0BA7 | Type 8 */
int create_8(PartPtr p)
{
    if (p) {
        p->buffer = game_calloc(1, sizeof(Belt));
        if (!p->buffer) return 0;
        p->buffer->owner = p;
    }
    return 1;
}

/* 2354:0BE8 | Type 5 */
int create_5(PartPtr p)
{
    asm cmp word ptr [behavior_state+10],0x0
    asm jnz L0c3c
    _SI ^= _SI;
    _DI ^= _DI;
    asm jmp L0c33
L0bfa:
    _BX = _DI;
    _BX += _BX;
    asm mov word ptr [behavior_state+8+bx],si
L0c02:
    asm inc si
    asm jz L0c16
    asm push si
    asm push word ptr [part_anims+10]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L0c02
L0c16:
    _BX = _DI;
    _BX += _BX;
    asm mov word ptr [behavior_state+20+bx],si
L0c1e:
    asm inc si
    asm jz L0c32
    asm push si
    asm push word ptr [part_anims+10]
    CALL(frame_end);
    asm add sp,0x4
    _AX |= _AX;
    asm jz L0c1e
L0c32:
    asm inc di
L0c33:
    asm cmp di,0x5
    asm jl L0bfa
    asm mov word ptr [behavior_state+18],si
L0c3c:
    asm mov ax,word ptr p
    asm or ax,word ptr p[2]
    asm jz L0c52
    asm push word ptr p[2]
    asm push word ptr p
    CALL(reset_5);
    asm add sp,0x4
L0c52:
    asm mov ax,0x1
    return _AX;
}

/* 2354:0C59 | Type 5 */
void reset_5(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_DEFAULT_W]
    asm add ax,0xffe0
    asm mov bx,0x10
    asm cwd
    asm idiv bx
    _SI = _AX;
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+8+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
    asm mov es:[bx+P_SAVED_FRAME],ax
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [radii_5+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_RADIUS],ax
    _AX ^= _AX;
    asm mov es:[bx+P_STATE],ax
    asm mov es:[bx+P_SAVED_STATE],ax
    _BX = _SI;
    asm shl bx,0x2
    asm mov al,byte ptr [hubs_5+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_HUB_X],al
    _BX = _SI;
    asm shl bx,0x2
    asm mov al,byte ptr [hubs_5+2+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_HUB_Y],al
    _AX = _SI;
    _AX += _AX;
    asm mov bx,word ptr [part_types+10]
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

/* 2354:0CE3 | Type 5 */
int collide_5(PartPtr p)
{
    PartPtr belt = p->neighbor;
    int speed = belt->state;
    int step;

    if ((!p->edge && !(p->flags2 & 0x1000)) ||
        (p->impact_angle >= -2048 && p->impact_angle <= 2048)) {
        step = __abs__(speed) << 11;
        if (speed > 0) {
            p->velocity.x += step;
            if ((int)(_AX = p->velocity.x) > step) p->velocity.x = step;
        } else if (speed < 0) {
            p->velocity.x -= step;
            if ((int)(_AX = p->velocity.x) < step) p->velocity.x = 0 - step;
        }
    } else if (p->edge == 2 && !(p->flags2 & 0x1000)) {
        step = __abs__(speed) << 11;
        if (speed < 0) {
            p->velocity.x += step;
            if ((int)(_AX = p->velocity.x) > step) p->velocity.x = step;
        } else if (speed > 0) {
            p->velocity.x -= step;
            if ((int)(_AX = p->velocity.x) < step) p->velocity.x = 0 - step;
        }
    }
    return 1;
}

/* 2354:0DBC | Type 5 */
void update_5(PartPtr p)
{
    int local[2];
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jz L0e0a
    asm push word ptr p[2]
    asm push bx
    CALL(belt_partner);
    asm add sp,0x4
    asm mov word ptr local[2],dx
    asm mov word ptr local[0],ax
    _AX |= _DX;
    asm jz L0e0a
    asm les bx,dword ptr local[0]
    asm cmp word ptr es:[bx+P_TYPE],0xe
    asm jz L0df4
    asm cmp word ptr es:[bx+P_TYPE],0x56
    asm jnz L0e0a
L0df4:
    asm les bx,dword ptr local[0]
    asm mov ax,es:[bx+P_PREV_FRAME]
    asm cmp ax,es:[bx+P_OLD_FRAME]
    asm jnz L0e0a
    asm les bx,dword ptr p
    asm mov word ptr es:[bx+P_STATE],0x0
L0e0a:
    asm les bx,dword ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jnz L0e17
    asm jmp L0eb6
L0e17:
    asm mov ax,es:[bx+P_WIDTH]
    asm add ax,0xffe0
    asm mov bx,0x10
    asm cwd
    asm idiv bx
    _SI = _AX;
    asm mov bx,word ptr p
    asm cmp word ptr es:[bx+P_STATE],0x0
    asm jng L0e64
    asm inc word ptr es:[bx+P_FRAME]
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+10+bx]
    asm jnz L0eb6
    asm test byte ptr [render_flags],0x1
    asm jz L0e5a
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+20+bx]
    asm mov bx,word ptr p
    asm mov es:[bx+P_FRAME],ax
    asm jmp L0eb6
L0e5a:
    asm les bx,dword ptr p
    asm sub word ptr es:[bx+P_FRAME],0x2
    asm jmp L0eb6
L0e64:
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_FRAME]
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+20+bx]
    asm jz L0e82
    asm mov bx,word ptr p
    _BX = _SI;
    _BX += _BX;
    asm cmp ax,word ptr [behavior_state+8+bx]
    asm jnz L0eaf
L0e82:
    asm test byte ptr [render_flags],0x1
    asm jz L0e9b
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+10+bx]
    asm dec ax
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
    asm jmp L0eb6
L0e9b:
    _BX = _SI;
    _BX += _BX;
    asm mov ax,word ptr [behavior_state+8+bx]
    asm add ax,0x2
    asm les bx,dword ptr p
    asm mov es:[bx+P_FRAME],ax
    asm jmp L0eb6
L0eaf:
    asm les bx,dword ptr p
    asm dec word ptr es:[bx+P_FRAME]
L0eb6:;
}

/* 2354:0EB9 | Type 5 */
void resize_5(PartPtr p)
{
    asm les bx,dword ptr p
    asm mov ax,es:[bx+P_DEFAULT_W]
    asm mov es:[bx+P_WIDTH],ax
    asm mov ax,es:[bx+P_DEFAULT_H]
    asm mov es:[bx+P_HEIGHT],ax
    asm push word ptr p[2]
    asm push bx
    CALL(reset_5);
    asm add sp,0x4
}
