static __attribute__((always_inline)) inline int
branch_at(unsigned input, const int threshold, const int secondary)
{
    asm goto("cmp %w[value], #%c[threshold]\n\t"
             "b.eq %l[taken]\n\t"
             ".pushsection __example_tags,\"a\"\n\t"
             ".hword %c[threshold], %[secondary]\n\t"
             ".popsection"
             : : [value] "r" (input), [threshold] "i" (threshold),
                 [secondary] "n" (secondary)
             : "cc" : taken);
    return 23;
taken:
    return 41;
}

int branch_test(unsigned input)
{
    return branch_at(input, 15 + 2, -3);
}

int branch_test_alt(unsigned input)
{
    return branch_at(input, 42, -7);
}
