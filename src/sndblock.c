/* Read a whole stream and reject short reads. Return its size when requested. */
#include "driver.h"
#pragma warn -rvl

/* 3C60:2E96 */
Block read_sound_block(int file, long length, long *size, int kind)
{
    long bytes;
    Block data;

    _DI = (unsigned)size;
    data = 0;
    asm push word ptr length+2
    asm push word ptr length
    asm mov ax,offset block_mode
    asm push ax
    asm push word ptr file
    _AX ^= _AX;
    asm push ax
    asm call far ptr open_sound_stream
    asm add sp,0ah
    _SI = _AX;
    _AX |= _AX;
    asm jl output_size
    bytes = sound_stream_size(_AX);
    asm push word ptr kind
    asm push word ptr bytes+2
    asm push ax
    asm call far ptr alloc_sound
    asm add sp,6
    STORE_RESULT(data);
    _AX |= _DX;
    asm jz close_stream
    asm push word ptr bytes
    asm push word ptr data+2
    asm push word ptr data
    asm push si
    asm call far ptr read_sound_stream
    asm add sp,8
    _DX ^= _DX;
    asm cmp dx,word ptr bytes+2
    asm jnz short_read
    asm cmp ax,word ptr bytes
    asm jz close_stream
short_read:
    asm push word ptr kind
    asm push word ptr data+2
    asm push word ptr data
    asm call far ptr free_sound
    asm add sp,6
    data = 0;
close_stream:
    close_sound_stream(_SI);
output_size:
    _DI |= _DI;
    asm jz done
    TEST_PAIR(data);
    asm jz done
    LOAD_PAIR(bytes);
    asm mov [di+2],ax
    asm mov [di],dx
done:
    RETURN_PAIR(data);
}
