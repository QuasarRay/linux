typedef __SIZE_TYPE__ size_type;
static inline __attribute__((always_inline)) size_type measure_member(const char *p)
{
    return __builtin_dynamic_object_size(p, 1);
}

size_type unproved_member(void)
{
    struct record { char first[5]; char value[13]; char tail[24]; } item = {0};
    return measure_member(&item.value[3]);
}
