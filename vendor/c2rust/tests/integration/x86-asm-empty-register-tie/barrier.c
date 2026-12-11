unsigned long preserve_asm_barrier(unsigned long input)
{
    unsigned long result;
    __asm__("" : "=r"(result) : "0"(input));
    __asm__ volatile("" : "+r"(result));
    return result;
}
