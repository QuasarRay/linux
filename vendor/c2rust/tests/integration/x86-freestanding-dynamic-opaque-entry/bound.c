typedef __SIZE_TYPE__ size_type;

static __attribute__((always_inline)) inline
size_type native_member(const char *const p
                            __attribute__((pass_dynamic_object_size(1))))
{
    return __builtin_dynamic_object_size(p, 1);
}

size_type opaque_entry(const char *p)
{
    size_type result = __builtin_choose_expr(0, 3, native_member(p));
    return result;
}

/* Keep the out-of-line symbol without introducing a C caller. */
extern __typeof__(opaque_entry) opaque_entry;
static void *marker __attribute__((used, section(".discard.addressable"))) =
    (void *)(__UINTPTR_TYPE__)&opaque_entry;

size_type checked_local(void)
{
    struct { char first[5]; char following[7]; } value;
    return native_member(value.first);
}
