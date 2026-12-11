typedef __SIZE_TYPE__ size_type;

static __attribute__((noinline))
size_type take_extent(const char *const p
                      __attribute__((pass_dynamic_object_size(1))))
{
    return __builtin_dynamic_object_size(p, 1);
}

size_type choose_array_bytes(unsigned int which)
{
    char short_array[13], long_array[29];
    return take_extent(which ? short_array : long_array);
}
