typedef __SIZE_TYPE__ usize;
static __attribute__((noinline)) usize cannot_prove(
    const char *const __attribute__((pass_dynamic_object_size(1))) p)
{
    return __builtin_dynamic_object_size(p, 1);
}
usize caller_with_runtime_pointer(const char *p)
{
    return cannot_prove(p);
}
