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

unsigned long opaque_zero(unsigned long *dst, const unsigned long *peer, unsigned int nbits)
{
    if (dst == peer)
        return 1;
    return zero_like(dst, nbits);
}
