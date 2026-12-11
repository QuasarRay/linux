typedef __SIZE_TYPE__ size_type;

static __attribute__((always_inline)) inline
size_type measure(const char *const p, unsigned int *events)
{
    *events += 2;
    return __builtin_dynamic_object_size(p, 0);
}

static __attribute__((noinline))
size_type from_hidden_base(const char *const p
                          __attribute__((pass_dynamic_object_size(0))), unsigned int *events)
{
    return measure(p, events);
}

size_type incoming_bound_is_not_reproof(unsigned int *events)
{
    char bytes[13];
    return from_hidden_base(bytes, events);
}
