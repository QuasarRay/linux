typedef __SIZE_TYPE__ size_type;

size_type external_cursor(unsigned long *dst, unsigned int offset)
{
    return __builtin_dynamic_object_size(&dst[offset], 0);
}

static __attribute__((always_inline)) inline
size_type wrapper(unsigned long *p, unsigned int offset)
{
    return external_cursor(p, offset);
}

static __attribute__((always_inline)) inline
size_type caller(unsigned long *p, unsigned int offset)
{
    return wrapper(p, offset);
}

size_type known_object(void)
{
    unsigned long bytes[8];
    return caller(bytes, 2);
}
