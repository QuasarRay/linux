typedef __SIZE_TYPE__ size_type;

size_type move_words(unsigned long *dst, const unsigned long *src, size_type count, int which)
{
    size_type dest_bound = __builtin_dynamic_object_size(dst, 0);
    size_type source_bound = __builtin_dynamic_object_size(src, 1);
    size_type length = count;
    __asm__ ("" : "=r" (length) : "0" (length));
    (void)__builtin_memmove(dst, src, length);
    return which ? source_bound : dest_bound;
}
