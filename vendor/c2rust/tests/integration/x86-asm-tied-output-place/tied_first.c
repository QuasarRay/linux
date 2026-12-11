unsigned tied_reads_before_output(unsigned value)
{
    const unsigned left = value & 0xffff0000U;
    const unsigned right = value << 16;
    unsigned output;
    __asm__("addl %2, %0"
            : "=r"(output)
            : "0"(left), "r"(right));
    return output;
}
