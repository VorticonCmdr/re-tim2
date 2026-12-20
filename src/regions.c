/* 1562:08FB. Allocation and recycling of dirty rectangles. */
#include "field.h"

void *calloc(unsigned, unsigned);
void free(void *);

int init_regions(int count)
{
    Region *r;
    int i;

    if (!free_regions && count) {
        region_pool = free_regions = r = calloc(sizeof(Region), count);
        for (i = 0; i < count - 1; r++, i++)
            r->next = r + 1;
    }
    return free_regions ? 1 : 0;
}

void close_regions(void)
{
    if (region_pool) {
        free(region_pool);
        region_pool = 0;
    }
}

void recycle_regions(void)
{
    Region *r;
    for (r = regions; r && r->next; r = r->next) {
    }
    if (r) {
        r->next = free_regions;
        free_regions = regions;
        regions = 0;
    }
}
