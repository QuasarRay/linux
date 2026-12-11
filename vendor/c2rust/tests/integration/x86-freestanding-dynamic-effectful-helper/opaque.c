typedef __SIZE_TYPE__ size_type;

static __attribute__((always_inline)) inline
size_type measure(const char *const p, unsigned int *events)
{
    *events += 2;
    return __builtin_dynamic_object_size(p, 0);
}

size_type unknown_bound(const char *p, unsigned int *events)
{
    return measure(p, events);
}
