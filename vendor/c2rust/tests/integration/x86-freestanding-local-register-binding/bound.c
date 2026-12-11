unsigned bound_input(unsigned value, unsigned left)
{
    register unsigned src __asm__("eax") = value;
    __asm__("addl %%eax, %0" : "+r"(left) : "r"(src) : "cc");
    return left;
}

unsigned bound_output(unsigned value)
{
    register unsigned out __asm__("%edx");
    __asm__("movl %1, %%edx" : "=r"(out) : "r"(value));
    return out;
}

unsigned char bound_byte(unsigned char value)
{
    register unsigned char out __asm__("rdx");
    __asm__("movb %1, %%dl" : "=r"(out) : "q"(value));
    return out;
}

unsigned bound_placeholder(unsigned value)
{
    register unsigned out __asm__("edx");
    __asm__("movl %k1, %k0" : "=r"(out) : "r"(value));
    return out;
}
