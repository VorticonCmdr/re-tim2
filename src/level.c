/* Overlay 69. Level files, puzzle setup and the editor's saved machine. */
#include "level.h"
#include "sim.h"
#include "sound.h"
#include "solve.h"
#include "hints.h"
#include "hintdata.h"
#include "progpart.h"
#include "progress.h"
#include "partbin.h"
#include "files.h"
#include "gameheap.h"

#define LEVEL_MAGIC 0xacef
#define LEVEL_VERSION 0x113
#define PULLEY 7
#define BELT 8
#define ROPE 10
#define MATERIAL 87

/* The two block copies in load_level cover DS:6887 through DS:6A4E. */
typedef struct LevelInfo {
    char name[40], goal[400];
    int view_x, view_y, air_density, gravity, saved_x, saved_y, sound;
    unsigned char player, status;
} LevelInfo;
typedef char check_level_info[sizeof(LevelInfo) == 456 ? 1 : -1];

extern LevelInfo saved_level;
extern char level_name[40], level_goal[400], level_path[];
#define LEVEL_INFO (*(LevelInfo *)level_name)

extern Hint far hints[MAX_HINTS];
extern unsigned char status_color;
extern int bin_mode, turn, level_dirty, allow_builtin, disk_error;
extern unsigned level_magic, level_version;
extern int bad_part_type, part_index;
extern PartPtr far *part_table;

int open_output(char *, char *);
int close_output(int);
int resource_seek(int, long, int);
void resource_setbuf(int, char *);
unsigned char read_u8(int);
unsigned read_u16(int);
int read_i16(int);
unsigned read_string(int, char far *, unsigned);
int write_u8(int, unsigned char);
int write_i8(int, signed char);
int write_u16(int, unsigned);
int write_i16(int, int);
unsigned write_string(int, const char far *, unsigned);
char *strcpy(char *, const char *);
void far *allocate(unsigned long, int, int);
void deallocate(void far *);
int reclaim_memory(void);
PartPtr take_part(void);
void clear_list_c(void);
void insert_part(PartPtr, PartPtr *, int);
void reset_part_size(PartPtr);
void reset_level(void);
void save_frame_history(void);
void restore_machine(void);
void select_default_cursor(void);
void remove_current_part(void);
int init_material(PartPtr);

int part_number(PartPtr p)
{
    PartPtr q;
    register int i, number = -1;

    if (p) {
        i = 0;
        q = first_candidate(0x3000);
        while (q) {
            if (q == p) {
                q = 0;
                number = i;
            } else {
                q = next_candidate(q, 0x1000);
                i++;
            }
        }
    }
    return number;
}

PartPtr numbered_part(int number)
{
    if (number == -1) return 0;
    return part_table[number];
}

/* Both lists share a numbering space. Allocate them before reading any
   records so a belt, rope or socket can refer to a later part. */
static void allocate_parts(int count)
{
    register int i;

    part_table = allocate(count * sizeof(PartPtr), 11, 0);
    if (part_table)
        for (i = 0; i < count; i++) part_table[i] = take_part();
}

static void read_part(int file, PartPtr p)
{
    unsigned has_belt, has_rope, number, skip, flags, flags2, flags3;
    int i, type;
    Belt *belt;
    PartPtr q;
    Material *material;
    register Rope *rope;

    type = read_u16(file);
    flags = read_u16(file);
    flags2 = read_u16(file);
    /* The original leaves flags3 unset for files older than 1.01. */
    if (level_version >= 0x101) {
        flags3 = read_u16(file);
        flags3 &= ~0x10;
    }
    flags &= 0x8000;
    flags2 &= 0x32;
    flags3 &= 0x140;
    p->type = type;
    if (type < PART_TYPE_COUNT) {
        p->flags = part_types[type]->flags | flags;
        p->flags2 = part_types[type]->flags2 | flags2;
        p->flags3 = part_types[type]->flags3 | flags3;
    } else {
        p->flags |= 0x10;
        bad_part_type = 1;
    }
    p->saved_flags2 = p->flags2;
    p->saved_frame = read_i16(file);
    p->saved_state = read_i16(file);
    p->size.x = read_i16(file);
    p->size.y = read_i16(file);
    p->default_size.x = read_i16(file);
    p->default_size.y = read_i16(file);
    p->saved_position.x = read_i16(file);
    p->saved_position.y = read_i16(file);
    p->span_a[0] = read_i16(file);

    has_belt = read_u16(file);
    p->hub.x = read_u8(file);
    p->hub.y = read_u8(file);
    p->radius = read_i16(file);
    if (level_version <= 0x108) {
        p->radius = (p->radius + 1) / 2;
        p->hub.x += p->radius;
        p->hub.y += p->radius;
    }
    if (has_belt) {
        belt = p->buffer = game_calloc(1, sizeof(Belt));
        belt->owner = p;
        number = read_u16(file);
        belt->first = numbered_part(number);
        number = read_u16(file);
        belt->last = numbered_part(number);
        if (belt->first) belt->first->buffer = belt;
        if (belt->last) belt->last->buffer = belt;
    }

    for (i = 0; i < 2; i++) {
        has_rope = read_u16(file);
        p->anchor[i].x = read_u8(file);
        p->anchor[i].y = read_u8(file);
        if (has_rope) {
            rope = p->ropes[i] = game_calloc(1, sizeof(Rope));
            p->ropes[i]->owner = p;
            number = read_u16(file);
            rope->first = numbered_part(number);
            rope->saved_first = rope->first;
            number = read_u16(file);
            rope->last = numbered_part(number);
            rope->saved_last = rope->last;
            rope->first_slot = read_u8(file);
            rope->saved_first_slot = rope->first_slot;
            rope->last_slot = read_u8(file);
            rope->saved_last_slot = rope->last_slot;
            if (rope->first) rope->first->ropes[rope->first_slot] = rope;
            if (rope->last) rope->last->ropes[rope->last_slot] = rope;
        }
    }
    for (i = 0; i < 2; i++) {
        number = read_u16(file);
        p->connection.paths.live[i] = p->connection.paths.saved[i] = numbered_part(number);
    }
    if (level_version >= 0x101) {
        for (i = 4; i < 6; i++) {
            number = read_u16(file);
            p->connection.links[i] = numbered_part(number);
        }
    }
    if (p->type == PULLEY) {
        number = read_u16(file);
        if ((q = numbered_part(number)) != 0) p->ropes[1] = q->ropes[0];
    }
    if (level_version <= 0x101) {
        skip = read_u16(file);
        if (skip) {
            for (i = 0; i < skip; i++) {
                read_u8(file);
                read_u8(file);
            }
        }
    }

    switch (p->type) {
    case MATERIAL:
        init_material(p);
        if (level_version >= 0x111) {
            material = p->connection.aux;
            material->density = read_i16(file);
            material->bounce = read_i16(file);
            material->friction = read_i16(file);
            material->acceleration = read_i16(file);
            p->mass = read_i16(file);
            p->saved_frame = read_i16(file);
        }
        break;
    case 91: case 92: case 93: case 95:
        part_types[p->type]->create(p);
        break;
    case 21: case 26: case 38: case 96: case 120:
        if (p->connection.links[4]) p->connection.links[4]->socket = 0;
        if (p->connection.links[5]) p->connection.links[5]->socket = 1;
        break;
    }

    if (type < PART_TYPE_COUNT) p->vertex_count = part_types[p->type]->vertex_count;
    p->flags2 = p->saved_flags2;
    p->frame = p->saved_frame;
    p->state = p->saved_state;
    p->position = p->saved_position;
    finish_part(p);
    if (type < PART_TYPE_COUNT && p->vertex_count && !part_types[p->type]->shared_storage)
        p->storage = game_calloc(p->vertex_count, sizeof(Vertex));
    if (type < PART_TYPE_COUNT) part_types[p->type]->reset(p);
}

static void read_part_list(int file, register PartPtr *head, int count)
{
    PartPtr *list = head;
    PartPtr p;
    register int i;

    head[0] = head[1] = 0;
    for (i = 0; i < count; i++) {
        p = numbered_part(part_index);
        read_part(file, p);
        insert_part(p, list, 1);
        part_index++;
    }
}

static void read_level(char *path)
{
    register int file, i;
    int count_a, count_b;
    char buffer[528];

    if ((file = open_output(path, "rb")) != 0) {
        resource_setbuf(file, buffer);
        level_magic = read_u16(file);
        if (level_magic == LEVEL_MAGIC) {
            level_version = read_u16(file);
            if (level_version >= 0x113) {
                status_color = read_u8(file);
                player_color = read_u8(file);
            }
            clear_hints();
            if (level_magic == LEVEL_MAGIC) {
                read_string(file, level_name, 0);
                read_string(file, level_goal, 0);
                if (level_magic != LEVEL_MAGIC) {
                    view_x = read_u16(file);
                    view_y = read_u16(file);
                }
                if (level_version >= 0x110) read_hints(file, level_version);
                if (bin_mode != 6) read_level_text();
            } else if (level_version >= 0x104) {
                read_string(file, level_goal, 0);
            } else {
                for (i = 0; i < 400; i++) level_goal[i] = 0;
            }
            air_density = read_i16(file);
            gravity = read_i16(file);
            update_part_forces();
            if (level_magic == LEVEL_MAGIC) {
                saved_x = read_i16(file);
                saved_y = read_i16(file);
                saved_x = saved_y = 0;
            }
            sound_id = read_i16(file);
            count_a = read_u16(file);
            count_b = read_u16(file);
            read_u16(file);
            part_index = 0;
            allocate_parts(count_a + count_b);
            read_part_list(file, &head_a, count_a);
            read_part_list(file, &head_b, count_b);
            if (level_version >= 0x107) read_goals(file, level_version);
            if (level_version >= 0x108 && level_version <= 0x109)
                read_hints(file, level_version);
            deallocate(part_table);
        }
        close_output(file);
    }
}

static void write_part(int handle, PartPtr p)
{
    register int file = handle;
    int has_belt, has_rope, number;
    Material *material;
    Belt *belt;
    Rope *rope;
    register int i;

    write_u16(file, p->type);
    write_u16(file, p->flags);
    write_u16(file, p->saved_flags2);
    if (p->flags3 & 0x1000) write_u16(file, p->flags3 | 0x40);
    else write_u16(file, p->flags3);
    write_i16(file, p->saved_frame);
    write_i16(file, p->saved_state);
    write_i16(file, p->size.x);
    write_i16(file, p->size.y);
    write_i16(file, p->default_size.x);
    write_i16(file, p->default_size.y);
    write_i16(file, p->saved_position.x);
    write_i16(file, p->saved_position.y);
    write_i16(file, p->span_a[0]);

    if (p->type == BELT) has_belt = 1;
    else has_belt = 0;
    write_u16(file, has_belt);
    write_i8(file, p->hub.x);
    write_i8(file, p->hub.y);
    write_i16(file, p->radius);
    if (has_belt) {
        belt = p->buffer;
        number = part_number(belt->first);
        write_u16(file, number);
        number = part_number(belt->last);
        write_u16(file, number);
    }
    for (i = 0; i < 2; i++) {
        if (!i && (p->type == ROPE || p->type == PULLEY || p->type == 76))
            has_rope = 1;
        else has_rope = 0;
        write_u16(file, has_rope);
        write_i8(file, p->anchor[i].x);
        write_i8(file, p->anchor[i].y);
        if (has_rope) {
            rope = p->ropes[0];
            number = part_number(rope->first);
            write_u16(file, number);
            number = part_number(rope->last);
            write_u16(file, number);
            write_u8(file, rope->first_slot);
            write_u8(file, rope->last_slot);
        }
    }
    for (i = 0; i < 2; i++) {
        number = part_number(p->connection.links[i]);
        write_u16(file, number);
    }
    for (i = 4; i < 6; i++) {
        number = part_number(p->connection.links[i]);
        write_u16(file, number);
    }
    if (p->type == PULLEY) {
        if ((rope = p->ropes[1]) != 0) number = part_number(rope->owner);
        else number = -1;
        write_u16(file, number);
    }
    if (p->type == MATERIAL) {
        material = p->connection.aux;
        write_i16(file, material->density);
        write_i16(file, material->bounce);
        write_i16(file, material->friction);
        write_i16(file, material->acceleration);
        write_i16(file, p->mass);
        write_i16(file, p->saved_frame);
    }
}

static void write_part_list(register int file, register PartPtr *head, int list)
{
    PartPtr p;

    (void)list;
    for (p = *head; p; p = p->next) write_part(file, p);
}

static void write_part_count(int file, register PartPtr *head)
{
    register int count = 0;
    PartPtr p;

    for (p = *head; p; p = p->next) count++;
    write_u16(file, count);
}

static int write_level(char *path)
{
    register int file, result = -1;

    level_magic = LEVEL_MAGIC;
    level_version = LEVEL_VERSION;
    if ((file = open_output(path, "wb")) != 0) {
        write_u16(file, level_magic);
        write_u16(file, level_version);
        write_u8(file, status_color);
        write_u8(file, player_color);
        write_string(file, level_name, 0);
        write_string(file, level_goal, 0);
        write_hints(file);
        write_i16(file, air_density);
        write_i16(file, gravity);
        write_i16(file, saved_x);
        write_i16(file, saved_y);
        write_i16(file, sound_id);
        write_part_count(file, &head_a);
        write_part_count(file, &head_b);
        write_u16(file, 0);
        write_part_list(file, &head_a, 0);
        write_part_list(file, &head_b, 1);
        write_goals(file);
        result = !close_output(file);
        if (!result) {
            remove_file(path);
            result = -1;
        }
    }
    return result;
}

void advance_level(void)
{
    load_level(next_puzzle(-1), mode);
}

void load_level(register char *path, register int new_mode)
{
    select_default_cursor();
    saved_level = LEVEL_INFO;
    reset_level();
    if (path) strcpy(level_path, path);
    bad_part_type = 0;
    read_level(level_path);
    restore_machine();
    save_frame_history();
    save_frame_history();
    if (path) play_sound(sound_id, 0, 0, 1);
    else if (new_mode == 9) sound_id = saved_level.sound;
    else LEVEL_INFO = saved_level;
    mode = new_mode;
    if (new_mode != 1 && new_mode != 6) setup_puzzle();
    else setup_editor();
    update_joints(0);
    level_dirty = 1;
    reset_view(1);
}

int save_level(char *path)
{
    int result;

    while (!(result = write_level(path)) && !disk_error && reclaim_memory()) {
        /* Retry after releasing unused resources. */
    }
    return result;
}

int is_level(char *path)
{
    unsigned magic;
    register int file;

    if ((file = open_output(path, "rb")) != 0) {
        magic = read_u16(file);
        if (magic == LEVEL_MAGIC) {
            close_output(file);
            return 1;
        }
    }
    close_output(file);
    return 0;
}

/* The address of each head acts as a sentinel with a Part.next field. */
#define LIST_HEAD(i) ((PartPtr)((i) ? &head_a : &head_b))

void setup_puzzle(void)
{
    PartPtr p, q, other, prev;
    unsigned old_tool, old_action;
    register int i, frame;

    if (level_magic == LEVEL_MAGIC) {
        clear_list_c();
        old_tool = tool;
        old_action = action;
        for (i = 0; i < 2; i++) {
            p = LIST_HEAD(i);
            while ((p = p->next) != 0) p->flags |= 0x8000;
        }
        for (i = 0; i < 2; i++) {
            prev = LIST_HEAD(i);
            while ((p = prev->next) != 0) {
                if (mode == 9 && !(p->flags3 & 0x140)) {
                    p->flags &= ~0x8000;
                } else if (p->type == PULLEY && !(p->flags3 & 0x40)) {
                    q = p;
                    current_part = 0;
                    while (!current_part && q->type == PULLEY && q->connection.links[0]) {
                        other = q->connection.links[0];
                        if (other->connection.links[0] == q)
                            current_part = other->ropes[0]->owner;
                        if (other->connection.links[1] == q)
                            current_part = other->ropes[1]->owner;
                        q = other;
                    }
                    if (current_part) {
                        tool = 8;
                        action = IDLE;
                        remove_current_part();
                    }
                    current_part = p;
                    action = IDLE;
                    tool = 8;
                    remove_current_part();
                } else if (!(p->flags3 & 0x40)) {
                    frame = 0;
                    if (p->type == MATERIAL) {
                        init_material(p);
                        frame = p->frame;
                    }
                    p->frame = p->saved_frame = frame;
                    if (p->flags2 & 0x10) part_types[p->type]->flip(p, 1);
                    if (p->flags2 & 0x20) part_types[p->type]->flip(p, 2);
                    p->saved_flags2 = p->flags2;
                    reset_part_size(p);
                    part_types[p->type]->resize(p);
                    finish_part(p);
                    part_types[p->type]->reset(p);
                    current_part = p;
                    remap_goal(p);
                    action = IDLE;
                    tool = 8;
                    remove_current_part();
                }

                /* Removing a connected part can also unlink the predecessor. */
                if (prev != (PartPtr)&head_a && prev != (PartPtr)&head_b && (prev->flags & 0x800))
                    prev = LIST_HEAD(i);
                else if (prev->next == p) prev = p;
            }
        }
        tool = old_tool;
        action = old_action;
    }
    current_part = 0;
}

void setup_editor(void)
{
    PartPtr p;
    register int i;

    for (i = 0; i < 2; i++) {
        p = LIST_HEAD(i);
        while ((p = p->next) != 0) {
            p->flags &= ~0x8000;
            if (p->flags3 & 0x1000) p->flags3 &= ~0x40;
            if (!allow_builtin) p->flags3 &= ~0x100;
        }
    }
    clear_list_c();
    reset_view(1);
}

void read_level_text(void)
{
    register int i, file;

    if (!(file = open_output("LEVELS.INF", "rb"))) return;
    if (read_u16(file) > turn) {
        resource_seek(file, turn * 2, 1);
        resource_seek(file, read_u16(file), 0);
        read_string(file, level_name, 0);
        read_string(file, level_goal, 0);
        for (i = 0; i < MAX_HINTS; i++) read_string(file, hints[i].text, 0);
    }
    close_output(file);
}
