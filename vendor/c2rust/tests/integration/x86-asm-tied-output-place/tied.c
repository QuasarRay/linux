unsigned tied_reads_before_output(unsigned value)
{
    __asm__("addl %1, %0"
            : "=r"(value)
            : "r"(value << 16), "0"(value & 0xffff0000U));
    return value;
}
