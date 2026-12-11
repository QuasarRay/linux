void from_int(unsigned char *dst, unsigned int mask)
{
    asm volatile("lock orb %b1,%0" : "+m"(*dst) : "iq"(mask) : "cc");
}

void from_byte(unsigned char *dst, unsigned char mask)
{
    asm volatile("lock orb %b1,%0" : "+m"(*dst) : "q"(mask) : "cc");
}

unsigned full_width(unsigned mask)
{
    unsigned result;
    asm("movl %k1,%0" : "=r"(result) : "q"(mask));
    return result;
}

int flag_at(const unsigned long *value, unsigned long index)
{
    _Bool present;
    asm("btq %2,%1" : "=@ccc"(present) : "m"(*value), "Ir"(index));
    return present;
}

void *keep_pointer(void *p)
{
    void *result;
    asm("movq %q1,%0" : "=r"(result) : "q"(p));
    return result;
}
