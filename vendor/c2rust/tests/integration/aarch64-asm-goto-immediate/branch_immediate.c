int branch_test(unsigned input)
{
    asm goto("cmp %w[value], #%c[threshold]\n\t"
             "b.eq %l[taken]\n\t"
             ".pushsection __example_tags,\"a\"\n\t"
             ".hword %c[threshold], %[secondary]\n\t"
             ".popsection"
             : : [value] "r" (input), [threshold] "i" (15 + 2),
                 [secondary] "n" (-3)
             : "cc" : taken);
    return 23;
taken:
    return 41;
}
