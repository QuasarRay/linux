typedef __SIZE_TYPE__ size_type;
static inline __attribute__((always_inline)) size_type measure_whole(const char *p)
{
    return __builtin_dynamic_object_size(p, 0);
}

size_type side_effect(unsigned *state)
{
    char bytes[13] = {0};
    return measure_whole(&bytes[(*state)++]);
}
