char *end_of_buffer(char *buf, unsigned long sz)
{
    char *end = buf + sz;
    if (end < buf)
        end = (void *)-1;
    return end;
}

char *previous_address(char *p)
{
    return --p;
}

char *subtract_offset(char *p, long offset)
{
    return p - offset;
}
