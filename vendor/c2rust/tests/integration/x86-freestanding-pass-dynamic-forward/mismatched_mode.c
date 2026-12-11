typedef __SIZE_TYPE__ usize;
static __attribute__((noinline)) usize member_bound(
    const char *const __attribute__((pass_dynamic_object_size(1))) p)
{
    return __builtin_dynamic_object_size(p, 1);
}
static __attribute__((noinline)) usize unlike_mode(
    const char *const __attribute__((pass_dynamic_object_size(0))) p)
{
    return member_bound(p);
}
usize caller_with_different_mode(void)
{
    struct { char first[16]; char second[24]; } buf;
    return unlike_mode(&buf.first[3]);
}
