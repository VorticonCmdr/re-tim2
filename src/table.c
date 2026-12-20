/* 1436:0D7A. Two operations supplied by overlay 68. */
void prepare_entry(int index);
void clear_entry(int index);
void overlay_prepare(int index);
void overlay_clear(int index);

void prepare_all(void)
{
    int i;
    for (i = 0; i < 281; i++)
        prepare_entry(i);
}

void prepare_entry(int index)
{
    clear_entry(index);
    overlay_prepare(index);
}

void clear_all(void)
{
    int i;
    for (i = 0; i < 281; i++)
        clear_entry(i);
}

void clear_entry(int index)
{
    overlay_clear(index);
}
