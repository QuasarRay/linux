typedef __SIZE_TYPE__ size_type;
static inline __attribute__((always_inline)) size_type measure_whole(const char *p)
{
    return __builtin_dynamic_object_size(p, 0);
}
size_type (*selected)(const char *) = measure_whole;
