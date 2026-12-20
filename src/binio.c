/* 336B:0498. Signed and unsigned scalar pairs have separate entries.
   The original readers return the local value even after a short read. */
int read_byte(int);
unsigned resource_read(void *, unsigned, unsigned, int);
unsigned resource_write(const void *, unsigned, unsigned, int);
int write_byte(int, int);

signed char read_i8(int file)
{
    return read_byte(file);
}

unsigned char read_u8(int file)
{
    return read_byte(file);
}

#define SCALAR_READER(name, type) \
type name(int file) \
{ \
    type value; \
    resource_read(&value, sizeof(value), 1, file); \
    return value; \
}

SCALAR_READER(read_i16, int)
SCALAR_READER(read_u16, unsigned)
SCALAR_READER(read_i32, long)
SCALAR_READER(read_u32, unsigned long)

/* Include the terminator in the count. Zero requests the maximum length. */
unsigned read_string(register int file, char far *text, unsigned limit)
{
    register unsigned count = 0;
    if (file && text) {
        if (!limit) limit = 0xffff;
        while (limit--) {
            count++;
            if (!(*text++ = read_byte(file))) break;
        }
    }
    return count;
}

#define SCALAR_WRITER(name, type) \
int name(int file, type value) \
{ \
    return resource_write(&value, sizeof(value), 1, file); \
}

SCALAR_WRITER(write_i8, signed char)
SCALAR_WRITER(write_u8, unsigned char)
SCALAR_WRITER(write_i16, int)
SCALAR_WRITER(write_u16, unsigned)
SCALAR_WRITER(write_i32, long)
SCALAR_WRITER(write_u32, unsigned long)

unsigned write_string(register int file, const char far *text, unsigned limit)
{
    register unsigned count = 0;
    if (file && text) {
        if (!limit) limit = 0xffff;
        while (limit--) {
            count++;
            if (!write_byte((unsigned char)*text, file) || !*text++) break;
        }
    }
    return count;
}
