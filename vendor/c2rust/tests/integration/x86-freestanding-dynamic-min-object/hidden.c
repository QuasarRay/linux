typedef __SIZE_TYPE__ size_type;

static __attribute__((noinline))
size_type take_extent(const unsigned short *const p
                      __attribute__((pass_dynamic_object_size(2))))
{
    return __builtin_dynamic_object_size(p, 2);
}

size_type measure_min_object(unsigned int index)
{
    unsigned short items[17] = {0};
    return index <= 17 ? take_extent(index + items) : 0;
}
