typedef __SIZE_TYPE__ size_type;

size_type unproved_move(unsigned long *dst, const unsigned long *src, size_type count)
{
    size_type bound = __builtin_dynamic_object_size(dst, 0);
    (void)__builtin_memmove(dst, src, count);
    return bound;
}

size_type known_call(void)
{
    unsigned long dst[6] = {0};
    unsigned long src[6] = {0};
    return unproved_move(dst, src, 3 * sizeof(*dst));
}
