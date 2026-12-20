/* 4449:0000. One position and child flag per nesting level. */
unsigned chunk_depth = 0;
int has_children[2] = {0, 0};
long payload_start[2] = {0, 0};
