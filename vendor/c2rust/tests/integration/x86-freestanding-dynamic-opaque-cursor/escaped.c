typedef __SIZE_TYPE__ size_type;

static __attribute__((always_inline)) inline
void replace(unsigned long **p, unsigned long *other)
{
    *p = other;
}

size_type external_cursor(unsigned long *dst, unsigned int offset)
{
    unsigned long bytes[8];
    replace(&dst, bytes);
    return __builtin_dynamic_object_size(&dst[offset], 0);
}
