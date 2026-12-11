struct record { int pc, text; short flags, line; };
int run_probe(void)
{
    __auto_type flags = 1 | (9 << 8);
    __asm__ volatile("1: nop\n"
                     ".pushsection __bug_table,\"aw\"\n"
                     "2: .long 1b - .\n"
                     ".long %c[text] - .\n"
                     ".word %c[flags]\n"
                     ".word %c[line]\n"
                     ".org 2b + %c[size]\n"
                     ".popsection"
                     : : [text] "i" ("sample diagnostic"), [flags] "i" (flags),
                         [line] "i" (31), [size] "i" (sizeof(struct record)));
    return 17;
}
