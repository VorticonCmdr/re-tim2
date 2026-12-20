/* 3087:0000. Reuse the EMS heap on a block of conventional memory.
   Its header must start at offset zero, with the page count in word 0. */
#include "ems.h"

extern int far *local_heap;
extern void far *local_block, far *saved_ems_page;
extern unsigned char saved_ems_available, saved_ems_version;
extern int saved_no_ems;

void far *allocate(unsigned long, int, int);
void deallocate(void far *);
void enter_local_heap(void);
void leave_local_heap(void);

unsigned open_local_heap(int pages)
{
    if (pages > 0 && pages <= 4 && !local_heap) {
        local_block = allocate(((long)pages << 14) + 32, 0, 0);
        if (!local_block) return 0;
        /* Drop the offset and advance one paragraph in the segment word. */
        local_heap = (int far *)(((unsigned long)local_block & 0xffff0000UL) + 0x10000UL);
        *local_heap = pages;
    }
    return (unsigned)((unsigned long)local_heap >> 16);
}

void close_local_heap(void)
{
    if (local_heap) {
        local_heap = 0;
        deallocate(local_block);
        local_block = 0;
    }
}

void far *allocate_local(unsigned long bytes, int kind, int flags)
{
    void far *block;
    if (!local_heap || !bytes || bytes > 65500UL) return 0;
    enter_local_heap();
    block = allocate_ems(bytes, kind, flags);
    leave_local_heap();
    return block;
}

void free_local(void far *block)
{
    if (local_heap && block) {
        enter_local_heap();
        free_ems(block);
        leave_local_heap();
    }
}

void enter_local_heap(void)
{
    saved_ems_available = ems_available;
    saved_ems_version = ems_version;
    saved_no_ems = no_ems;
    saved_ems_page = ems_page;
    ems_available = 1;
    ems_version = 1;
    no_ems = 0;
    ems_page = local_heap;
}

void leave_local_heap(void)
{
    ems_available = saved_ems_available;
    ems_version = saved_ems_version;
    no_ems = saved_no_ems;
    ems_page = saved_ems_page;
}
