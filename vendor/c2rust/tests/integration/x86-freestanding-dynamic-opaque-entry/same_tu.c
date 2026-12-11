typedef __SIZE_TYPE__ size_type;

static __attribute__((always_inline)) inline
size_type native_member(const char *const p
                            __attribute__((pass_dynamic_object_size(1))))
{
    return __builtin_dynamic_object_size(p, 1);
}

size_type may_inline_in_this_file(const char *p)
{
    return native_member(p);
}

size_type known_inline_caller(void)
{
    char bytes[17];
    return may_inline_in_this_file(bytes);
}
