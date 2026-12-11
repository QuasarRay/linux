typedef __SIZE_TYPE__ size_type;
static __attribute__((noinline)) size_type reverse_mode(const char *const __attribute__((pass_dynamic_object_size(1))) p)
{
    return __builtin_dynamic_object_size(p, 0);
}
size_type check_reverse(void)
{
    char bytes[13];
    return reverse_mode(bytes);
}
