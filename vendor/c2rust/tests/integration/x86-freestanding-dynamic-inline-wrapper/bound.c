typedef __SIZE_TYPE__ size_type;
struct record { char first[5]; char value[13]; char tail[24]; };

static inline __attribute__((always_inline)) size_type measure_whole(const char *p)
{
    return __builtin_dynamic_object_size(p, 0);
}

size_type through_member(void)
{
    struct record item = {0};
    return measure_whole(&item.value[3]);
}

size_type through_array(void)
{
    char bytes[13] = {0};
    return measure_whole(bytes + 4);
}

size_type through_array_runtime(size_type offset)
{
    char bytes[13] = {0};
    return offset <= sizeof bytes ? measure_whole(bytes + offset) : 0;
}
