typedef __SIZE_TYPE__ size_type;

static __attribute__((always_inline)) inline
size_type measure(const char *const p, unsigned int *events)
{
    *events += 2;
    return __builtin_dynamic_object_size(p, 0);
}

typedef size_type (*measure_fn)(const char *, unsigned int *);

measure_fn expose_measure(void)
{
    return measure;
}
