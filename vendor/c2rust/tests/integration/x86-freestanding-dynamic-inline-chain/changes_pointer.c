typedef __SIZE_TYPE__ size_type;
static inline __attribute__((always_inline)) size_type inner(const char *p)
{
    return __builtin_dynamic_object_size(p, 0);
}

static inline __attribute__((always_inline)) size_type moves(const char *p)
{
    return inner(p + 1);
}

size_type shifted_object(void)
{
    char bytes[13] = {0};
    return moves(bytes + 2);
}
