typedef __SIZE_TYPE__ size_type;

static __attribute__((always_inline)) inline
size_type native_member(const char *const p
                            __attribute__((pass_dynamic_object_size(1))))
{
    return __builtin_dynamic_object_size(p, 1);
}

size_type prior_effect(const char *p)
{
    char bytes[9];
    p = bytes;
    return native_member(p);
}
