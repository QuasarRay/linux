typedef __SIZE_TYPE__ size_type;

size_type external_cursor(unsigned long *dst, unsigned int mode, unsigned int offset)
{
    size_type result;
    dst[0] = 42;
    if (offset >= 4)
        return 7;
    if (mode)
        result = __builtin_dynamic_object_size(&dst[offset], 1);
    else
        result = __builtin_dynamic_object_size(dst + offset, 0);
    (void)__builtin_memset(&dst[offset], 0, sizeof(*dst));
    return result;
}

static __attribute__((always_inline, gnu_inline, unused, no_instrument_function)) inline
size_type unused_wrapper(unsigned long *p, unsigned int offset)
{
    return external_cursor(p, 0, offset);
}

static __attribute__((always_inline)) inline
size_type unused_parent(unsigned long *p, unsigned int offset)
{
    return unused_wrapper(p, offset);
}

extern __typeof__(external_cursor) external_cursor;
static void *marker __attribute__((used, section(".discard.addressable"))) =
    (void *)(__UINTPTR_TYPE__)&external_cursor;
