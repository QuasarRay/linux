typedef __SIZE_TYPE__ size_type;
extern size_type observe_pointer(void *);

size_type unproved_move(unsigned long *dst, const unsigned long *src, size_type count)
{
    size_type bound = __builtin_dynamic_object_size(dst, 0);
    return bound + observe_pointer(__builtin_memmove(dst, src, count));
}
