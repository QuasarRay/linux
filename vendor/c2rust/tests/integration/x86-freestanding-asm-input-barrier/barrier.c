static unsigned calls;

static unsigned sample(unsigned value)
{
    calls += (value & 7u) + 1u;
    return value ^ 0xffu;
}

unsigned observe_empty_register_barrier(unsigned value)
{
    calls = 0;
    __asm__ volatile ("" : : "r"(sample(value)) : "memory");
    return calls;
}
