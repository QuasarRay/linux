typedef __SIZE_TYPE__ size_type;

static inline __attribute__((always_inline)) size_type query(
    size_type count, const char *selected)
{
    return __builtin_dynamic_object_size(selected, 0);
}

size_type unknown_other_effect(unsigned *state)
{
    char bytes[13] = {0};
    return query((*state)++, bytes);
}
