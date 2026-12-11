extern unsigned quotient(unsigned, unsigned);
extern unsigned remainder(unsigned, unsigned);
extern unsigned compound_quotient(unsigned, unsigned long);
extern unsigned compound_remainder(volatile unsigned *, unsigned);
extern unsigned counted_quotient(unsigned, unsigned);

int main(void)
{
    unsigned v = 37;
    return quotient(37, 5) != 7
        || remainder(37, 5) != 2
        || compound_quotient(37, 5) != 7
        || compound_quotient(37, 1UL << 32) != 0
        || compound_remainder(&v, 5) != 2 || v != 2
        || counted_quotient(37, 5) != 114;
}
