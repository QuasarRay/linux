extern unsigned long per_cpu_example;

unsigned long load_per_cpu(void)
{
    unsigned long value;
    __asm__("movq %%gs:%a1, %0" : "=r"(value) : "i" (&per_cpu_example));
    return value;
}
