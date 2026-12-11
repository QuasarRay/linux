typedef __SIZE_TYPE__ size_type;
struct record { char first[5]; char value[13]; char tail[24]; };

static inline __attribute__((always_inline)) size_type inner(const char *p)
{
    return __builtin_dynamic_object_size(p, 0);
}

static inline __attribute__((always_inline)) size_type middle(const char *p)
{
    return inner(p);
}

static inline __attribute__((always_inline)) size_type outer(const char *p)
{
    return middle(p);
}

size_type chain_member(void)
{
    struct record item = {0};
    return outer(&item.value[3]);
}

size_type chain_array_runtime(size_type offset)
{
    char bytes[13] = {0};
    return offset <= sizeof bytes ? outer(bytes + offset) : 0;
}
