typedef __SIZE_TYPE__ size_type;
static unsigned long bytes[8];

size_type external_cursor(unsigned long *dst, unsigned int offset)
{
    if (dst == bytes)
        return __builtin_dynamic_object_size(&dst[offset], 0);
    return 0;
}
