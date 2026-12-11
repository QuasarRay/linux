typedef __SIZE_TYPE__ size_type;

size_type observed_whole, observed_member;

static __inline__ __attribute__((__always_inline__))
int record_sizes(size_type n, size_type whole, size_type member)
{
    observed_whole = whole;
    observed_member = member;
    return n != 0;
}

static __inline__ __attribute__((__gnu_inline__, __unused__, __no_instrument_function__, __always_inline__))
void clear_inline(unsigned long *dst, unsigned int nbits)
{
    const size_type length = ((nbits + 63U) & ~63U) / 8;
    if (__builtin_constant_p(nbits) && nbits <= 64 && nbits > 0) {
        *dst = 0;
    } else {
        (void)({
            const size_type size = length;
            record_sizes(size, __builtin_dynamic_object_size(dst, 0),
                         __builtin_dynamic_object_size(dst, 1)),
            __builtin_memset(dst, 0, size);
        });
    }
}

void clear_external(unsigned long *dst, const unsigned long *peer, unsigned int nbits)
{
    unsigned status;
    if (dst == peer)
        return;
    clear_inline(dst, nbits);
    for (unsigned int word = 0; word < nbits / 64; ++word)
        dst[word] = 23 + word;
}

struct words { unsigned long front; unsigned long data[2]; unsigned long tail; };
unsigned long clear_known(void)
{
    struct words local = {22, {8, 11}, 44};
    clear_inline(local.data, 65);
    return local.data[0] + local.data[1] + local.front + local.tail;
}

static __inline__ __attribute__((__always_inline__, __gnu_inline__, __unused__))
void unused_header_asm(void)
{
    __asm__ __volatile__("nop");
}

static __inline__ __attribute__((__always_inline__))
void unused_header_parent(void)
{
    unused_header_asm();
}

__asm__(".section \".export_symbol\",\"a\" ; __export_symbol_unused_header_parent: ; "
        ".asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad unused_header_parent ; .previous");
