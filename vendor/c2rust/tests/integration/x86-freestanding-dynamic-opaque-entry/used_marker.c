typedef __SIZE_TYPE__ size_type;

static __attribute__((always_inline)) inline
size_type native_member(const char *const p
                            __attribute__((pass_dynamic_object_size(1))))
{
    return __builtin_dynamic_object_size(p, 1);
}

size_type marker_entry(const char *p)
{
    return native_member(p);
}

static void *const marker __attribute__((used, section(".discard.addressable"))) =
    (void *)(__UINTPTR_TYPE__)&marker_entry;

size_type call_marker(void)
{
    char bytes[23];
    return ((size_type (*)(const char *))marker)(bytes);
}
