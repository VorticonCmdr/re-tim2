/* 131D: memory budget, allocation policy and low-memory startup. */
#include "ems.h"
#include "gameheap.h"

extern char *memory_error, *memory_available, *memory_required;
extern char *easy_start_disk, *easy_start_setup, *quit_prompt;
extern char install_probe[], probe_mode[], install_retry[], retry_mode[];
extern char install_program[];
extern int far *local_heap;
extern void *memory_arg;
extern unsigned char far keyboard_probe;

void far *alloc_pixels(long, int, int);
void free_pixels(void far *);
int open_resources(void);
int reclaim_memory(void);
int printf(const char *, ...);
void *fopen(const char *, const char *);
int fclose(void *);
int getch(void);
int execl(const char *, const char *, ...);
void exit(int);
void offer_setup(void);

#define SEGMENT_BASE(p) (((unsigned long)(p) & 0xffff0000UL) >> 12)
#define EMS_BYTES ((long)(ems_pages + 4) << 14)

unsigned long init_memory(unsigned long wanted, unsigned long expanded, int override)
{
    unsigned long largest;
    long used, available, ems;
    void far *p;

    largest = (unsigned long)alloc_pixels(-1L, 0, 0);
    p = alloc_pixels(largest, 0, 0);
    free_pixels(p);
    /* open_resources shares the first code segment with startup. */
    used = SEGMENT_BASE(p) + 0x120 - SEGMENT_BASE(open_resources);
    available = used + largest - wanted;
    ems = -expanded;
    prepare_ems(4);
    if (restore_ems())
        ems = EMS_BYTES - expanded;
    if ((available < 0 || ems < 0) && !override) {
        printf(memory_error);
        printf(memory_available, available + wanted, ems + expanded);
        printf(memory_required, wanted, expanded);
        offer_setup();
    }
    return ems;
}

/* Borland pushes the two 16-bit arguments kind and flags as the low
   and high words of options. The allocator tests the combined mask. */
void far *allocate(unsigned long size, unsigned long options)
{
    register int retry = (options & 2) ? 1 : 0;
    void far *p;
    unsigned long available;

    memory_arg = &size;
    p = 0;
    while (!p) {
        /* Skip EMS if the keyboard interrupt has a breakpoint here. */
        if (keyboard_probe != 0xcc && (options & 1)) {
            prepare_ems(4);
            if (size == 0xffffffffUL) {
                available = 0;
                if (map_ems(0))
                    available = EMS_BYTES;
                return (void far *)available;
            }
            p = allocate_ems(size, (int)options, options >> 16);
        }
        if (!p && (options & 8))
            p = allocate_local(size, (int)options, options >> 16);
        if (!p && (options & 4))
            p = (options & 0x10000UL) ?
                game_calloc((unsigned)size, 1) : game_malloc((unsigned)size);
        if (!p)
            p = alloc_pixels(size, 0, (options >> 16) & 1);
        if (!p && retry && !reclaim_memory())
            retry = 0;
        if (!p && !retry)
            return 0;
    }
    return p;
}

void deallocate(void far *p)
{
    register unsigned seg;

    if (p) {
        seg = (unsigned long)p >> 16;
        memory_arg = &p;
        if (map_ems(0) && seg == (unsigned long)ems_page >> 16)
            free_ems(p);
        else if (local_heap && seg == (unsigned long)local_heap >> 16)
            free_local(p);
        else if (seg == _DS)
            game_free((void *)p);
        else
            free_pixels(p);
    }
}

void offer_setup(void)
{
    printf(easy_start_disk);
    if (!fclose(fopen(install_probe, probe_mode)))
        printf(easy_start_setup);
    printf(quit_prompt);
    for (;;) {
        switch (getch()) {
        case 27:
            release_default_ems();
quit:
            exit(1);
            break;
        case 13:
            release_default_ems();
            if (fclose(fopen(install_retry, retry_mode)))
                goto quit;
            execl(install_program, 0);
            break;
        }
    }
}
