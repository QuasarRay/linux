typedef __SIZE_TYPE__ size_type;

static __attribute__((always_inline)) inline
size_type measure(const char *const p, unsigned int choose, unsigned int *events)
{
    *events += 2;
    if (choose == 0)
        return 7;
    *events *= 3;
    return __builtin_dynamic_object_size(p, 0);
}

size_type record_and_measure(unsigned int select, unsigned int index, unsigned int *events)
{
    char bytes[13];
    return index <= 13 ? measure(bytes + index, select, events) : 0;
}

size_type record_fixed_extent(unsigned int *events)
{
    char bytes[9];
    return measure(bytes, 1, events);
}
