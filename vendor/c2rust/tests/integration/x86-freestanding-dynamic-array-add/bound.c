typedef __SIZE_TYPE__ size_type;

static __attribute__((noinline)) size_type measured(
    const char *const __attribute__((pass_dynamic_object_size(1))) pointer)
{
    return __builtin_dynamic_object_size(pointer, 1);
}

size_type direct_plus(size_type offset)
{
    char array[17];
    return offset <= sizeof array ?
        __builtin_dynamic_object_size(array + offset, 0) : 0;
}

size_type hidden_commuted_add(unsigned offset)
{
    char array[23];
    return offset <= sizeof array ? measured(offset + array) : 0;
}
