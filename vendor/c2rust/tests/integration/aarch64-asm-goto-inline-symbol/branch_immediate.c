struct site_data {
    unsigned pad;
    char address[8];
};
extern struct site_data anchor, other_anchor;

static __attribute__((always_inline)) inline int
branch_for_site(char * const base, const unsigned adjustment, unsigned input)
{
    char *site = &((char *)base)[adjustment];

    asm goto("cmp %w[value], #17\n\t"
             "b.eq %l[taken]\n\t"
             ".pushsection __example_sites,\"a\"\n\t"
             ".p2align 3\n\t"
             ".xword %c[key] - .\n\t"
             ".popsection"
             : : [value] "r" (input), [key] "i" (site)
             : "cc" : taken);
    return 23;
taken:
    return 41;
}

int branch_test(unsigned input)
{
    return branch_for_site(&anchor.address[0], 3, input);
}

int branch_test_alt(unsigned input)
{
    return branch_for_site(&other_anchor.address[0], 1, input);
}
