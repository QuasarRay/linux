typedef __SIZE_TYPE__ size_type;

size_type external_cursor(unsigned long *dst, unsigned int offset)
{
    unsigned long bytes[8];
    dst = bytes;
    return __builtin_dynamic_object_size(&dst[offset], 0);
}
