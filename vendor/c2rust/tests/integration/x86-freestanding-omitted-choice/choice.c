static int take(int value, unsigned *calls)
{
    *calls += 1;
    return value;
}

static unsigned long fallback(unsigned long value, unsigned *calls)
{
    *calls += 10;
    return value;
}

unsigned long mixed_choice(int n, unsigned long other, unsigned *calls)
{
    return take(n, calls) ?: fallback(other, calls);
}

void discard_choice(int n, unsigned long other, unsigned *calls)
{
    (void)(take(n, calls) ?: fallback(other, calls));
}
