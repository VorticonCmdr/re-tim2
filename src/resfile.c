/* 0000:02A3. Resource volumes and file I/O for the medium model. */
#include "gameheap.h"

#define VOLUME_LIMIT 5
#define OPEN_LIMIT 10
#define NAME_BYTES 13
#define CRITICAL_ERROR 0x24
#define EOF (-1)

typedef unsigned char Byte;
typedef struct File {
    int level;
    unsigned flags;
} File;

typedef struct MapEntry {
    long key, offset;
} MapEntry;

typedef struct Volume {
    char name[NAME_BYTES];
    int index;
    File *file;
    long position;
    int reserved;
    MapEntry far *entries;
} Volume;

typedef struct ResourceFile {
    int volume;
    unsigned long start, length, position;
    int used;
    File *file;
} ResourceFile;

typedef char check_volume_size[sizeof(Volume) == 28 ? 1 : -1];
typedef char check_resource_size[sizeof(ResourceFile) == 18 ? 1 : -1];

typedef void interrupt (*Handler)();
Handler getvect(int);
void setvect(int, Handler);
void far *allocate(unsigned long, int, int);
void deallocate(void far *);
File *fopen(char *, char *);
int fclose(File *);
unsigned fread(void *, unsigned, unsigned, File *);
unsigned fwrite(const void *, unsigned, unsigned, File *);
int fseek(File *, long, int);
long ftell(File *);
int fgetc(File *);
int fputc(int, File *);
void setbuf(File *, char *);
char *strncpy(char *, const char *, unsigned);
char *strcpy(char *, const char *);
int stricmp(char *, char *);

extern Byte key_indices[], key_weights[];
extern char map_name[], read_modes[][3];
extern File *cached_handle, *last_read_handle, *last_file;
extern ResourceFile *cached_resource, resource_files[];
extern Volume volumes[];
extern int write_failed, probing_cd, disk_error;
extern Byte map_loaded, opening_file, disk_failed, reopen_volume, resource_count;
extern long current_key;
extern int current_volume, cd_volume, volume_count;
extern Handler saved_handler;

void interrupt resource_error();
void select_volume(int);
int find_entry(ResourceFile *);
ResourceFile *lookup_file(File *);
int read_byte(int);

/* The count in the volume header is followed by key/offset pairs.
   The allocator clears the extra entry that terminates the search. */
#define READ_VOLUME(index_number) do { \
    fread(volume->name, NAME_BYTES, 1, file); \
    fread(&count, 2, 1, file); \
    volume->entries = entry = allocate((count + 1) * sizeof(MapEntry), 9, 1); \
    volume->index = (index_number); \
    while (count--) { \
        fread(&key, 4, 1, file); \
        fread(&offset, 4, 1, file); \
        entry->key = key; \
        entry->offset = offset; \
        entry++; \
    } \
} while (0)

int open_resources(void)
{
    register File *file;
    register Volume *volume;
    MapEntry far *entry;
    int i, count;
    long key, offset;
    char *name;

    if (!map_loaded) {
        if (!saved_handler) {
            saved_handler = getvect(CRITICAL_ERROR);
            setvect(CRITICAL_ERROR, resource_error);
        }
        name = map_name;
        if ((file = fopen(name, read_modes[0])) == 0) goto done;
        fread(key_indices, 4, 1, file);
        fread(&count, 2, 1, file);
        volume_count += count;
        for (i = volume_count - count + 1; i <= volume_count; i++) {
            volume = &volumes[i];
            READ_VOLUME(i);
        }
        fclose(file);
        map_loaded = 1;
    }
done:
    return map_loaded;
}

int load_cd_data(char *name)
{
    register File *file;
    register Volume *volume;
    MapEntry far *entry;
    int count;
    long key, offset;
    Byte indices[4];

    if (!map_loaded) return 0;
    if (cd_volume) {
        if (volumes[cd_volume].entries) {
            deallocate(volumes[cd_volume].entries);
            volumes[cd_volume].entries = 0;
        }
        cd_volume = 0;
    }
    if (!name || (file = fopen(name, read_modes[1])) == 0) return 0;
    fread(indices, 4, 1, file);
    fread(&count, 2, 1, file);
    if (count != 1 || key_indices[0] != indices[0] || key_indices[1] != indices[1] ||
        key_indices[2] != indices[2] || key_indices[3] != indices[3]) {
        fclose(file);
        return 0;
    }
    cd_volume = volume_count + 1;
    volume = &volumes[cd_volume];
    READ_VOLUME(cd_volume);
    fclose(file);
    return 1;
}

void close_resources(void)
{
    register int i;

    for (i = 0; i <= VOLUME_LIMIT; i++) {
        if (volumes[i].entries) {
            deallocate(volumes[i].entries);
            volumes[i].entries = 0;
        }
    }
    if (saved_handler) {
        setvect(CRITICAL_ERROR, saved_handler);
        saved_handler = 0;
    }
    current_volume = cd_volume = 0;
    map_loaded = 0;
}

void reset_volume(void)
{
    reopen_volume = 1;
    select_volume(0);
}

/* Fold the path in place. Separators reset the filename accumulators
   but leave the weight cursor at its current position. */
long resource_key(Byte *name)
{
    register Byte *p;
    register int i;
    Byte *weight;
    long key;
    int sum, parity;
    Byte base[NAME_BYTES];

    if (!name) return current_key = 0;
    sum = parity = 0;
    for (p = name, weight = key_weights; *p; p++) {
        if (*p >= 'a' && *p <= 'z') *p ^= 0x20;
        sum += *p * *weight++;
        parity ^= *p;
        if (*p == '\\' || *p == ':') {
            sum = parity = 0;
            name = p + 1;
        }
    }
    strncpy((char *)base, (char *)name, NAME_BYTES);
    key = 0;
    for (i = 0; i < 4; i++) key = (key << 8) + base[key_indices[i]];
    key += sum * parity;
    return current_key = key;
}

int locate_resource(char *name, char *path, register long *start, long *length)
{
    register File *file;
    long offset;
    int found = 0;
    ResourceFile resource;

    if (volume_count) {
        resource_key((Byte *)name);
        found = find_entry(&resource);
    }
    if (!found) {
        file = fopen(name, read_modes[2]);
        if (file) {
            strcpy(path, name);
            *start = 0;
            fseek(file, 0L, 2);
            *length = ftell(file);
            fclose(file);
        }
        return file != 0;
    }
    strcpy(path, volumes[resource.volume].name);
    offset = resource.start;
    file = fopen(path, read_modes[3]);
    fseek(file, offset + NAME_BYTES, 0);
    fread(length, 4, 1, file);
    *start = offset + NAME_BYTES + 4;
    fclose(file);
    return 1;
}

#define SEARCH_VOLUME() do { \
    entry = volumes[index].entries; \
    while (entry->key && entry->key != key) entry++; \
} while (0)

#define FOUND_ENTRY() do { \
    resource->volume = index; \
    resource->start = entry->offset; \
    resource->length = resource->position = 0; \
    return 1; \
} while (0)

int find_entry(register ResourceFile *resource)
{
    int next, index;
    MapEntry far *entry;
    long key = current_key;
    int previous;

    if (cd_volume) {
        index = cd_volume;
        SEARCH_VOLUME();
        if (entry->key == key) FOUND_ENTRY();
    }
    if (!(index = current_volume)) index = 1;
    SEARCH_VOLUME();
    next = current_volume + 1;
    previous = current_volume - 1;
    while (entry->key != key && (previous > 0 || next <= volume_count)) {
        if (next <= volume_count) {
            index = next++;
            SEARCH_VOLUME();
        }
        if (entry->key != key && previous > 0) {
            index = previous--;
            SEARCH_VOLUME();
        }
    }
    if (entry->key == key) FOUND_ENTRY();
    return 0;
}

void select_volume(register int index)
{
    register Volume *volume;
    int failed = 0;

    if (!resource_count && index && fclose(fopen(volumes[index].name, read_modes[4])))
        failed = 1;
    if (index != current_volume || failed || reopen_volume) {
        volume = &volumes[current_volume];
        if (volume->file) {
            fclose(volume->file);
            volume->file = 0;
        }
        current_volume = index;
        volume = &volumes[current_volume];
        if (index) {
            opening_file = 1;
            while ((volume->file = fopen(volume->name, read_modes[5])) == 0) ;
            opening_file = 0;
        }
        volume->position = 0;
        lookup_file(0);
        reopen_volume = 0;
    }
}

void seek_volume(long offset)
{
    register Volume *volume = &volumes[current_volume];

    if (volume->position != offset) {
        fseek(volume->file, offset, 0);
        volume->position = offset;
    }
}

ResourceFile *lookup_file(File *handle)
{
    register ResourceFile *resource;
    int left;

    if (!handle) {
        cached_handle = 0;
        cached_resource = 0;
        return 0;
    }
    if (!volume_count) return 0;
    if (handle == cached_handle) return cached_resource;
    cached_handle = handle;
    for (resource = resource_files, left = OPEN_LIMIT;
         left && (File *)resource != handle; resource++, left--) ;
    if (!left || !resource->used) {
        resource = 0;
        cached_handle = 0;
    }
    return cached_resource = resource;
}

/* A handle can point to a CRT stream, a loose file in the handle table,
   or a slice of the shared stream for the currently selected volume. */
int open_output(char *name, char *mode)
{
    register ResourceFile *resource;
    register int left;
    File *file;
    char stored_name[NAME_BYTES];

    if (reopen_volume) select_volume(0);
    if (!name || !*name) return 0;
    open_resources();
    write_failed = 0;
    if (!volume_count) return (int)fopen(name, mode);
    last_file = 0;
    last_read_handle = 0;
    for (resource = resource_files, left = OPEN_LIMIT; left && resource->used;
         resource++, left--) ;
    if (!left) return 0;
    resource_key((Byte *)name);
    opening_file = 1;
    disk_failed = 0;
    file = fopen(name, mode);
    opening_file = 0;
    if (file) {
        resource->volume = 0;
        resource->start = resource->length = resource->position = 0;
        resource->used = 1;
        resource->file = file;
        resource_count++;
        return (int)resource;
    }
    if (!find_entry(resource)) return 0;
    select_volume(resource->volume);
    seek_volume(resource->start + resource->position);
    file = volumes[current_volume].file;
    fread(stored_name, NAME_BYTES, 1, file);
    fread(&resource->length, 4, 1, file);
    volumes[current_volume].position = resource->start = ftell(file);
    if (stricmp(stored_name, name)) return 0;
    resource->position = 0;
    resource->file = 0;
    resource->used = 1;
    resource_count++;
    return (int)resource;
}

#define DIRECT(file) (!volume_count || (resource = lookup_file((File *)(file))) == 0)

int close_output(int handle)
{
    register ResourceFile *resource;
    register int result = 0;

    if (!handle) return EOF;
    if (DIRECT(handle)) result = fclose((File *)handle);
    else {
        lookup_file(0);
        if (resource->file) result = fclose(resource->file);
        resource->used = 0;
        resource_count--;
    }
    write_failed |= result == EOF;
    return result;
}

unsigned resource_read(void *dest, unsigned size, unsigned count, int handle)
{
    register ResourceFile *resource;
    unsigned result, bytes;

    if (DIRECT(handle)) return fread(dest, size, count, (File *)handle);
    if (resource->file) return fread(dest, size, count, resource->file);
    bytes = size * count;
    while (bytes && bytes > resource->length - resource->position) {
        count--;
        bytes -= size;
    }
    select_volume(resource->volume);
    seek_volume(resource->start + resource->position);
    handle = (int)volumes[resource->volume].file;
    result = fread(dest, size, count, (File *)handle);
    bytes = result * size;
    resource->position += bytes;
    volumes[resource->volume].position += bytes;
    return result;
}

long read_far(void far *dest, long size, long count, register int handle)
{
    unsigned long bytes = size * count;
    unsigned long done = 0;
    Byte huge *p = dest;
    int ch;

    while (bytes--) {
        ch = read_byte(handle);
        if (ch == EOF) break;
        *p = ch;
        p++;
        done++;
    }
    return done / size;
}

int resource_seek(int handle, long offset, register int origin)
{
    register ResourceFile *resource;

    if (DIRECT(handle)) return fseek((File *)handle, offset, origin);
    if (resource->file) return fseek(resource->file, offset, origin);
    if (origin == 1) offset = resource->position + offset;
    else if (origin == 2) {
        if (resource->length <= offset) offset = 0;
        else offset = resource->length - offset;
    }
    if (resource->length < offset) offset = resource->length;
    resource->position = offset;
    return 0;
}

long resource_tell(register int handle)
{
    register ResourceFile *resource;

    if (DIRECT(handle)) return ftell((File *)handle);
    if (resource->file) return ftell(resource->file);
    return resource->position;
}

long resource_start(int handle)
{
    register ResourceFile *resource;

    if (DIRECT(handle) || resource->file) return 0;
    return resource->start;
}

char *volume_name(int handle)
{
    register ResourceFile *resource;

    if (DIRECT(handle) || resource->file) return 0;
    return volumes[resource->volume].name;
}

void resource_rewind(int handle)
{
    resource_seek(handle, 0L, 0);
}

int read_byte(register int handle)
{
    register ResourceFile *resource;
    int ch;

    last_read_handle = (File *)handle;
    if (DIRECT(handle)) return fgetc(last_file = (File *)handle);
    if (resource->file) return fgetc(last_file = resource->file);
    if (resource->position >= resource->length) return EOF;
    select_volume(resource->volume);
    seek_volume(resource->start + resource->position);
    handle = (int)volumes[resource->volume].file;
    ch = fgetc(last_file = (File *)handle);
    resource->position++;
    volumes[resource->volume].position++;
    return ch;
}

int resource_eof(register int handle)
{
    register ResourceFile *resource;

    if (DIRECT(handle)) return ((File *)handle)->flags & 0x20;
    if (resource->file) return resource->file->flags & 0x20;
    return resource->position >= resource->length;
}

unsigned resource_write(const void *src, unsigned size, unsigned count, int handle)
{
    register ResourceFile *resource;
    register unsigned result;
    const void *buffer = src;

    if (DIRECT(handle)) result = fwrite(buffer, size, count, (File *)handle);
    else if (resource->file) result = fwrite(buffer, size, count, resource->file);
    else result = 0;
    write_failed |= result != count;
    return result;
}

int write_byte(int ch, int handle)
{
    register ResourceFile *resource;
    register int result;

    if (DIRECT(handle)) result = fputc(ch, (File *)handle);
    else if (resource->file) result = fputc(ch, resource->file);
    else result = EOF;
    write_failed |= result == EOF;
    return result;
}

void resource_setbuf(register int handle, char *buffer)
{
    register ResourceFile *resource;

    if (DIRECT(handle)) setbuf((File *)handle, buffer);
    else if (resource->file) setbuf(resource->file, buffer);
}

/* INT 24h. Borland maps the parameters to the saved register image. */
#pragma warn -par
void interrupt resource_error(unsigned bp, unsigned di, unsigned si,
                              unsigned ds, unsigned es, unsigned dx,
                              unsigned cx, unsigned bx, unsigned ax)
{
    ax = opening_file || probing_cd ? 3 : 1;
    disk_failed = 1;
    reopen_volume = 1;
    disk_error = (di & 15) | 16;
}

#pragma warn .par

int open(char *, int, ...);
int close(int);
long lseek(int, long, int);
int read(int, void *, unsigned);
void *malloc(unsigned);
void *calloc(unsigned, unsigned);
void free(void *);
char *strcat(char *, char *);
char *strchr(char *, int);
extern unsigned _stklen;

int open_descriptor(char *path, int flags)
{
    return open(path, flags);
}

int create_descriptor(char *path, int flags, int mode)
{
    return open(path, flags, mode);
}

int close_descriptor(int fd)
{
    return close(fd);
}

long seek_descriptor(int fd, long offset, int origin)
{
    return lseek(fd, offset, origin);
}

int read_descriptor(int fd, void *dest, unsigned count)
{
    void *buffer = dest;
    return read(fd, buffer, count);
}

void *game_malloc(register unsigned size)
{
    register void *p = malloc(size);
    unsigned end = (unsigned)p + size;
    if (end > 65535L - _stklen) {
        free(p);
        p = 0;
    }
    return p;
}

void *game_calloc(register unsigned count, unsigned size)
{
    register void *p = calloc(count, size);
    unsigned end = size * count + (unsigned)p;
    if (end > 65535L - _stklen) {
        free(p);
        p = 0;
    }
    return p;
}

void game_free(void *p)
{
    free(p);
}

char *append_tag(char *dest, char *src)
{
    return strcat(dest, src);
}

void copy_tag(char *dest, char *src)
{
    strcpy(dest, src);
}

char *find_tag_char(char *s, int ch)
{
    return strchr(s, ch);
}
