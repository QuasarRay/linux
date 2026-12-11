struct site_data {
    unsigned pad;
    char address[8];
};
extern struct site_data anchor;

int branch_test(unsigned input)
{
    asm goto("cmp %w[value], #17\n\t"
             "b.eq %l[taken]\n\t"
             ".pushsection __example_sites,\"a\"\n\t"
             ".p2align 3\n\t"
             ".xword %c[first] - ., %c[second] - .\n\t"
             ".popsection"
             : : [value] "r" (input), [first] "i" (&anchor.address[3]),
                 [second] "i" (&anchor.address[4] - 3)
             : "cc" : taken);
    return 23;
taken:
    return 41;
}
