static const unsigned static_quotient = 37u / 5u;
static unsigned denominator_calls;

static unsigned denominator(unsigned y)
{
    ++denominator_calls;
    return y;
}

unsigned quotient(unsigned x, unsigned y)
{
    return x / y;
}

unsigned remainder(unsigned x, unsigned y)
{
    return x % y;
}

unsigned compound_quotient(unsigned x, unsigned long y)
{
    x /= y;
    return x;
}

unsigned compound_remainder(volatile unsigned *x, unsigned y)
{
    *x %= y;
    return *x;
}

unsigned counted_quotient(unsigned x, unsigned y)
{
    denominator_calls = 0;
    unsigned q = x / denominator(y);
    return 100 * denominator_calls + q + static_quotient;
}
