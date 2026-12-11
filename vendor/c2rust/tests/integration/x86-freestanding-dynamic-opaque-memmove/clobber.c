typedef __SIZE_TYPE__ size_type;

size_type unproved_move(unsigned long *dst, const unsigned long *src, size_type count)
{
    size_type length = count;
    size_type bound = __builtin_dynamic_object_size(dst, 0);
    __asm__ ("" : "=r" (length) : "0" (length) : "memory");
    (void)__builtin_memmove(dst, src, length);
    return bound;
}
