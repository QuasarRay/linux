#define DELTA 0xdead000000000000UL
#define MARKER ((void *)0x122 + DELTA)
static void *const saved = MARKER;

unsigned long saved_address(void)
{
    return (unsigned long)saved;
}

unsigned long subtracted_address(void)
{
    return (unsigned long)((void *)0x140 - 0x20UL);
}
