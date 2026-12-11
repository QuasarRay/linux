typedef __SIZE_TYPE__ size_type;
struct record { char first[5]; char value[13]; char tail[24]; };

static inline __attribute__((always_inline)) size_type query(
    size_type count, const char *selected, const char *other)
{
    return __builtin_dynamic_object_size(selected, 0);
}

static inline __attribute__((always_inline)) size_type permute(
    const char *chosen, const char *ignored, size_type count)
{
    return query(count, chosen, ignored);
}

size_type selected_member(void)
{
    struct record item = {0};
    char wrong[3] = {0};
    return permute(&item.value[3], wrong, 5);
}

size_type selected_runtime(size_type offset)
{
    char bytes[13] = {0};
    char wrong[3] = {0};
    return offset <= sizeof bytes ? permute(bytes + offset, wrong, offset) : 0;
}
