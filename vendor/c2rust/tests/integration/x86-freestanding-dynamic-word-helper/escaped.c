typedef __SIZE_TYPE__ size_type;

/* Reduced shape of the pinned bitmap_zero macro/helper. */
static __inline__ __attribute__((__always_inline__))
unsigned long zero_like(unsigned long *dst, unsigned int nbits)
{
    unsigned int len = ((nbits + 63U) & ~63U) / 8;
    if (__builtin_constant_p(nbits) && nbits <= 64 && nbits > 0) {
        *dst = 0;
        return 0;
    }
    const size_type whole = __builtin_dynamic_object_size(dst, 0);
    const size_type member = __builtin_dynamic_object_size(dst, 1);
    (void)__builtin_memset(dst, 0, len);
    return (whole & 0xffffUL) | ((member & 0xffffUL) << 16);
}

struct words { unsigned long front; unsigned long data[2]; unsigned long tail; };

unsigned long known_zero(void)
{
    struct words local = {22, {8, 11}, 44};
    const unsigned long sizes = zero_like(local.data, 65);
    return sizes + local.data[0] + local.data[1] + local.front + local.tail;
}

unsigned long small_known_zero(void)
{
    struct words local = {22, {8, 11}, 44};
    const unsigned long sizes = zero_like(local.data, 64);
    return sizes + local.data[0] + local.data[1] + local.front + local.tail;
}

unsigned long direct_member(void)
{
    struct words local;
    return __builtin_dynamic_object_size(local.data, 1);
}

typedef unsigned long (*zero_helper)(unsigned long *, unsigned int);
zero_helper helper_address(void) { return zero_like; }
