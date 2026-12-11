typedef __SIZE_TYPE__ usize;
struct two_buffers { char first[16]; char second[24]; };

extern inline __attribute__((always_inline, gnu_inline, overloadable)) usize bounded_length(
    const char *const __attribute__((pass_dynamic_object_size(1))) p,
    usize requested)
{
    usize bound = __builtin_dynamic_object_size(p, 1);
    return requested < bound ? requested : bound;
}

usize member_limit(usize requested)
{
    struct two_buffers buf;
    return bounded_length(&buf.first[3], requested);
}

usize second_limit(usize requested)
{
    struct two_buffers buf;
    return bounded_length(&buf.second[7], requested);
}
