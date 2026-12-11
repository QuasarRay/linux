typedef __SIZE_TYPE__ size_type;

extern char *allocate_bytes(size_type count) __attribute__((alloc_size(1)));

static __attribute__((always_inline)) inline
size_type native_member(const char *const p
                            __attribute__((pass_dynamic_object_size(1))))
{
    return __builtin_dynamic_object_size(p, 1);
}

size_type dynamic_allocation(size_type count)
{
    char *result = allocate_bytes(count);
    return native_member(result);
}
