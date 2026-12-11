typedef __SIZE_TYPE__ usize;
static __attribute__((noinline)) usize guarded_bound(
    const char *const __attribute__((pass_dynamic_object_size(1))) p)
{
    return __builtin_dynamic_object_size(p, 1);
}
usize remaining(usize offset)
{
    char bytes[64];
    if (offset > sizeof bytes)
        return 0;
    return guarded_bound(&bytes[offset]);
}
