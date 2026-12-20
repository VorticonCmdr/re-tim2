/* 336B:0007. A four-character tag and a 32-bit length precede each
   payload. Bit 31 of the length marks a chunk containing other chunks. */
extern unsigned far chunk_depth;
extern int far has_children[2];
extern long far payload_start[2];

unsigned far_length(const char far *);
long resource_tell(int);
int resource_seek(int, long, int);
unsigned write_string(int, const char far *, unsigned);
int write_u32(int, unsigned long);

int begin_chunk(register int file, register char *tag)
{
    if (file && tag && far_length(tag) == 4 && chunk_depth < 2 &&
        (payload_start[chunk_depth] = resource_tell(file)) != -1L &&
        write_string(file, tag, 4) == 4 && write_string(file, "####", 4) == 4) {
        if (chunk_depth) has_children[chunk_depth - 1] = 1;
        has_children[chunk_depth] = 0;
        payload_start[chunk_depth] += 8;
        chunk_depth++;
        return 1;
    }
    return 0;
}

int end_chunk(register int file)
{
    long end, length;
    /* The unsigned long offset makes BCC emit SUB/SBB for the seek. */
    if (chunk_depth && (end = resource_tell(file)) != -1L &&
        (length = end - payload_start[chunk_depth - 1]) >= 0 &&
        !resource_seek(file, payload_start[chunk_depth - 1] - 4UL, 0)) {
        if (has_children[chunk_depth - 1]) length |= 0x80000000UL;
        if (write_u32(file, length)) {
            resource_seek(file, end, 0);
            chunk_depth--;
            return 1;
        }
    }
    return 0;
}
