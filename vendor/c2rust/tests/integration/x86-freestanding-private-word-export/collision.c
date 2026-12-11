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
void __export_symbol_clear_external(unsigned long *dst, unsigned int nbits)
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
    __export_symbol_clear_external(dst, nbits);
    for (unsigned int word = 0; word < nbits / 64; ++word)
        dst[word] = 23 + word;
}

struct words { unsigned long front; unsigned long data[2]; unsigned long tail; };
unsigned long clear_known(void)
{
    struct words local = {22, {8, 11}, 44};
    __export_symbol_clear_external(local.data, 65);
    return local.data[0] + local.data[1] + local.front + local.tail;
}

__asm__(".section \".export_symbol\",\"a\" ; __export_symbol_clear_external: ; "
        ".asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad clear_external ; .previous");

unsigned int unrelated_identity(unsigned int input)
{
    unsigned int value = input;
    __asm__ ("" : "=r" (value) : "0" (value));
    return value;
}

__asm__(".section \".export_symbol\",\"a\" ; __export_symbol_unrelated_identity: ; "
        ".asciz \"GPL\" ; .ascii \"MODULE_\" \"TEST\" \"\\0\" ; "
        ".balign 8 ; .quad unrelated_identity ; .previous");
