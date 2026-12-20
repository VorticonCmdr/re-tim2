/* 211B:140C. Angles wrap at 65536. The cosine table holds half a turn
   at 16 angle units per entry, with 14 fractional bits per value. */
#include "sim.h"

extern int far cos_table[2049], far atan_table[512];

/* The original reserves five bytes for conditional branches and three
   for unconditional ones. Preserve the unused space after short jumps. */
#define BRANCH_PAD asm nop; asm nop; asm nop

int trig_x(int angle)
{
    (void)angle;
    _BX = _SP;
    asm mov ax, ss:[bx+4]
    asm add ax, 0c000h
    asm shr ax, 1
    asm shr ax, 1
    asm shr ax, 1
    asm shr ax, 1
    asm test ax, 800h
    asm jz lookup
    BRANCH_PAD;
    asm neg ax
    asm add ax, 1000h
lookup:
    _BX = _AX;
    asm shl bx, 1
    asm mov ax, cs:cos_table[bx]
    return _AX;
}

int trig_y(int angle)
{
    (void)angle;
    _BX = _SP;
    asm mov ax, ss:[bx+4]
    asm shr ax, 1
    asm shr ax, 1
    asm shr ax, 1
    asm shr ax, 1
    asm test ax, 800h
    asm jz lookup
    BRANCH_PAD;
    asm neg ax
    asm add ax, 1000h
lookup:
    _BX = _AX;
    asm shl bx, 1
    asm mov ax, cs:cos_table[bx]
    return _AX;
}

/* 211B:1459. Measure the angle of a 16-bit vector from the positive
   x axis. SI and DI track signs while AX and BX hold magnitudes. */
int angle16(int x, int y)
{
    _AX = x;
    _BX = y;
    _SI = 1;
    asm cmp ax, 0
    asm jge positive_x
    BRANCH_PAD;
    asm neg si
    asm neg ax
positive_x:
    _DI = 1;
    asm cmp bx, 0
    asm jge positive_y
    BRANCH_PAD;
    asm neg di
    asm neg bx
positive_y:
    asm cmp ax, 0
    asm jne nonzero_x
    BRANCH_PAD;
    asm cmp bx, 0
    asm jne vertical
    BRANCH_PAD;
    asm mov ax, 0
    asm jmp done
vertical:
    asm mov ax, 1024
    asm jmp quadrant
    asm nop
nonzero_x:
    asm cmp bx, 0
    asm jne nonzero_y
    BRANCH_PAD;
    _AX ^= _AX;
    asm jmp quadrant
    asm nop
nonzero_y:
    if (_AX != _BX) goto unequal;
    BRANCH_PAD;
    asm mov ax, 512
    asm jmp quadrant
    asm nop
unequal:
    /* The carry flag still holds the unsigned comparison of |x| and |y|. */
    asm jb steep
    BRANCH_PAD;
    /* DX:AX = |y| << 9, BX = |x|. */
    _DH ^= _DH;
    _DL = _BH;
    _BH = _BL;
    _BL ^= _BL;
    asm xchg ax, bx
    asm shl ax, 1
    asm rcl dx, 1
    asm div bx
    _BX = _AX;
    asm shl bx, 1
    asm mov ax, cs:atan_table[bx]
    asm jmp quadrant
    asm nop
steep:
    /* Use the complementary angle for |x| < |y|. */
    _DH ^= _DH;
    _DL = _AH;
    _AH = _AL;
    _AL ^= _AL;
    asm shl ax, 1
    asm rcl dx, 1
    asm div bx
    _BX = _AX;
    asm shl bx, 1
    asm mov ax, 1024
    asm sub ax, cs:atan_table[bx]
quadrant:
    asm cmp si, 0
    asm jg check_y
    BRANCH_PAD;
    _BX = 2048;
    _BX -= _AX;
    _AX = _BX;
check_y:
    asm cmp di, 0
    asm jg scale
    BRANCH_PAD;
    _BX = 4096;
    _BX -= _AX;
    _AX = _BX;
scale:
    asm shl ax, 1
    asm shl ax, 1
    asm shl ax, 1
    asm shl ax, 1
done:
    return _AX;
}

#undef BRANCH_PAD

int atan_lookup(int index)
{
    _BX = index;
    asm shl bx, 1
    asm mov ax, cs:atan_table[bx]
    return _AX;
}

/* The medium-model stack is in DGROUP. IMUL leaves the signed long
   result directly in DX:AX, which is the Borland return convention. */
#pragma warn -rvl
long signed_product(int a, int b)
{
    (void)a;
    (void)b;
    _BX = _SP;
    asm mov ax, [bx+4]
    asm imul word ptr [bx+6]
}
#pragma warn .rvl
