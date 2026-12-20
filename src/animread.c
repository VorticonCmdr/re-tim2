/* 35E3:06D0. The order table, frames, tags and command words occupy
   a single allocation. Disk frame offsets are relative to the commands. */
signed char read_i8(int);
int read_i16(int);
unsigned read_u16(int);

Animation far *animation_data(int handle)
{
    Animation far *anim = resource_data(handle);
    unsigned far *order;
    AnimTag far *tag;
    int far *cmd, far *commands;
    AnimFrame far *frame;
    int op;
    char *name;
    unsigned version, orders, frames, tags, bytes, size, id;
    char far *p;
    int bitmaps[MAX_BITMAPS];
    register unsigned i;
    register int file;

    if (!anim) {
        if (!(file = open_bank(resource_name(handle)))) {
            bitmap_error = 2;
            return 0;
        }
        if (find_chunk(file, "ANM:", 0) == -1L ||
            read_i8(file) != 'T' || read_i8(file) != 'B') {
            close_bank(file);
            bitmap_error = 4;
            return 0;
        }
        version = read_u16(file);
        orders = read_u16(file);
        frames = read_u16(file);
        tags = read_u16(file);
        bytes = read_u16(file);
        if (version > 1001) {
            close_bank(file);
            bitmap_error = 4;
            return 0;
        }
        size = orders * sizeof(unsigned) + frames * sizeof(AnimFrame) +
               tags * sizeof(AnimTag) + bytes + sizeof(Animation) + sizeof(AnimTag);
        anim = allocate(size, 2, 1);
        if (!anim) {
            close_bank(file);
            return 0;
        }
        p = (char far *)(anim + 1);
        anim->order = orders ? (unsigned far *)p : 0;
        p += orders * sizeof(unsigned);
        anim->frames = frames ? (AnimFrame far *)p : 0;
        p += frames * sizeof(AnimFrame);
        anim->tags = tags ? (AnimTag far *)p : 0;
        p += tags * sizeof(AnimTag) + sizeof(AnimTag);
        anim->count = orders ? orders : frames;
        anim->width = read_u16(file);
        anim->height = read_u16(file);
        commands = (int far *)p;
        order = anim->order;
        for (i = orders; i; i--) {
            *order = read_u16(file);
            order++;
        }
        frame = anim->frames;
        for (i = frames; i; i--) {
            frame->x = read_i16(file);
            frame->y = read_i16(file);
            frame->w = read_i16(file);
            frame->h = read_i16(file);
            frame->commands = commands + read_u16(file);
            frame++;
        }
        tag = anim->tags;
        for (i = tags; i; i--) {
            tag->frame = read_u16(file);
            tag->id = read_u16(file);
            tag++;
        }
        size = bytes / 2;
        cmd = commands;
        while (size) {
            op = *cmd = read_i16(file);
            cmd++;
            for (i = command_words[op] - 1; i; i--) {
                *cmd = read_i16(file);
                cmd++;
            }
            size -= command_words[op];
        }

        /* Replace each nonzero bitmap tag with its resource handle. */
        clear_tags(ANIM_TAGS);
        read_tags(ANIM_TAGS, file, "TAG:");
        for (i = 0; i < MAX_BITMAPS; i++) bitmaps[i] = 0;
        cmd = commands;
        while ((op = *cmd) != END_ANIMATION) {
            switch (op) {
            case ANIM_BITMAP:
                id = cmd[1];
                if (id) {
                    if (!bitmaps[id]) {
                        name = tag_name(ANIM_TAGS, id);
                        bitmaps[id] = load_bitmap(name, bitmap_flags);
                    }
                    cmd[1] = bitmaps[id];
                }
                break;
            }
            cmd += command_words[op];
        }
        clear_tags(ANIM_TAGS);
        set_resource_data(handle, anim);
        close_bank(file);
    }
    return anim;
}

int animation_bitmaps(int handle, int *bitmaps)
{
    Animation far *anim = animation_data(handle);
    int far *cmd;
    int op, bitmap;
    unsigned i;
    if (!anim) return 0;
    for (i = 0; i < MAX_BITMAPS; i++) bitmaps[i] = 0;
    if (anim->frames && anim->frames->commands) {
        cmd = anim->frames->commands;
        while ((op = *cmd) != END_ANIMATION) {
            switch (op) {
            case ANIM_BITMAP:
                if ((bitmap = cmd[1]) != 0) {
                    for (i = 0; i < MAX_BITMAPS; i++)
                        if (!bitmaps[i] || bitmaps[i] == bitmap) break;
                    if (!bitmaps[i]) bitmaps[i] = bitmap;
                }
                break;
            }
            cmd += command_words[op];
        }
    }
    return 1;
}
