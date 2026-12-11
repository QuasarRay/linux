unsigned long touch_reserved(unsigned long input)
{
    unsigned long output;
    __asm__ volatile ("xor %%bh, %%bh\n\tmov %1, %0"
                      : "=r"(output) : "r"(input) : "ebx", "cc");
    return output;
}
