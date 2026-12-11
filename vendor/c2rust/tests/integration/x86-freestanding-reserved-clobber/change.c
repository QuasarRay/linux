unsigned long touch_reserved(unsigned long input)
{
    unsigned long output;
    __asm__ volatile ("xor %%ebx, %%ebx; mov $0, %%r8d\n\tmov %k1, %k0"
                      : "=r"(output) : "r"(input) : "ebx", "r8", "cc");
    return output;
}
