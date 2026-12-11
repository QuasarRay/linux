extern const unsigned long threshold;
int check_branch(unsigned long input)
{
    __asm__ goto(".if %c[limit] != 4\n\t"
                 ".error \"expected an undecorated assembler constant\"\n\t"
                 ".endif\n\t"
                 "cmpq %[limit], %[value]\n\t"
                 "je %l[equal]\n\t"
                 "cmpq %a[symbol], %[value]\n\t"
                 "je %l[match_symbol]"
                 :
                 : [limit] "i" (4), [value] "r" (input), [symbol] "i" (&threshold)
                 : "cc"
                 : equal, match_symbol);
    return 0;
equal:
    return 1;
match_symbol:
    return 2;
}
