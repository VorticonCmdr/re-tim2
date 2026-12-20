/* 1FAD:0DA5. Private pools and reusable buffers for the sound driver. */
typedef struct Channel {
    char unknown00[370];
    struct Channel far *next;
    char unknown176[4];
} Channel;

typedef struct SoundBlock {
    struct SoundBlock far *next;
    char unknown04[16];
} SoundBlock;

typedef char check_channel_size[sizeof(Channel) == 378 ? 1 : -1];
typedef char check_block_size[sizeof(SoundBlock) == 20 ? 1 : -1];

extern long music_bytes;
extern int pool_count, effect_bytes, *cache_list;
extern int loading_id, extra_buffer, music_owner, effect_owner;
extern void far *effect_buffer, far *music_buffer, far *special_buffer;
extern SoundBlock far *blocks, far *free_blocks;
extern Channel far *channels, far *free_channels;
extern unsigned char pools_ready;

void far *allocate(unsigned long, int, int);
void deallocate(void far *);
void far_fill(void far *, int, long);
int driver_release(int);
void close_sound_pools(void);

int init_sound_pools(void)
{
    SoundBlock far *block;
    Channel far *channel;
    int i;
    if (pools_ready) return 1;
    if (music_bytes) music_buffer = allocate(music_bytes, 2, 1);
    if (effect_bytes) effect_buffer = allocate(effect_bytes, 2, 1);
    if ((channel = free_channels = channels = allocate(8 * sizeof(Channel), 2, 1)) != 0)
        for (i = 7; i; channel++, i--)
            channel->next = channel + 1;
    if (pool_count) {
        if ((block = free_blocks = blocks = allocate(pool_count * sizeof(SoundBlock), 2, 1)) != 0)
            for (i = pool_count - 1; i; block++, i--)
                block->next = block + 1;
    }
    if ((!music_bytes || music_buffer) && (!effect_bytes || effect_buffer) &&
            channels && (!pool_count || blocks))
        pools_ready = 1;
    else
        close_sound_pools();
    return pools_ready;
}

void close_sound_pools(void)
{
    if (music_buffer) deallocate(music_buffer);
    if (effect_buffer) deallocate(effect_buffer);
    /* The original tests the free list before freeing the entire pool. */
    if (free_channels) deallocate(channels);
    if (blocks) deallocate(blocks);
    music_buffer = 0;
    effect_buffer = 0;
    channels = 0;
    blocks = 0;
    free_channels = 0;
    free_blocks = 0;
    pools_ready = 0;
}

void far *alloc_sound(long size, int kind)
{
    void far *p = 0;
    int *id;
    if (!pools_ready && !init_sound_pools()) return 0;
    if (kind == 7) kind = 4;
    if (kind == 6 || kind == 8 || kind == 9) return allocate(size, 4, 0);

    if (free_channels && kind == 2) {
        p = free_channels;
        free_channels = ((Channel far *)p)->next;
        far_fill(p, 0, size);
    } else if (free_blocks && kind == 3) {
        p = free_blocks;
        free_blocks = ((SoundBlock far *)p)->next;
        far_fill(p, 0, size);
    } else if (kind == 10)
        special_buffer = p = allocate(size, 11, 1);

    if (music_buffer && kind == 4 && loading_id >= 1000 &&
            music_bytes >= size && !music_owner) {
        p = music_buffer;
        music_owner = loading_id;
        far_fill(p, 0, size);
    }
    if (effect_buffer && kind == 4 && loading_id < 1000 && effect_bytes >= size) {
        for (id = cache_list; id && *id != -1 && *id != loading_id; id++) {
        }
        /* A null list lets any effect use the reserved buffer. */
        if (!id || *id == loading_id) {
            p = effect_buffer;
            if (effect_owner) driver_release(effect_owner);
            effect_owner = loading_id;
            far_fill(p, 0, size);
        }
    }
    if (!p) {
        p = allocate(size, 2, 1);
        if (p && kind == 4) extra_buffer = 1;
    }
    return p;
}

void free_sound(void far *p, int kind)
{
    if (kind == 6 || kind == 8 || kind == 9)
        deallocate(p);
    else if (kind == 2 && channels && (Channel far *)p >= channels &&
             channels + 8 > (Channel far *)p) {
        ((Channel far *)p)->next = free_channels;
        free_channels = p;
    } else if (kind == 3 && blocks && (SoundBlock far *)p >= blocks &&
               blocks + pool_count > (SoundBlock far *)p) {
        ((SoundBlock far *)p)->next = free_blocks;
        free_blocks = p;
    } else if (p == music_buffer)
        music_owner = 0;
    else if (p == effect_buffer)
        effect_owner = 0;
    else
        deallocate(p);
}
