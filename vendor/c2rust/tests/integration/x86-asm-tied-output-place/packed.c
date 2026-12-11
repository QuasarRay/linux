struct __attribute__((packed, aligned(8))) packed_result {
    unsigned char prefix;
    unsigned result;
};

unsigned tied_reads_before_output(unsigned value)
{
    struct packed_result slot = { 7, value };
    __asm__("addl %1, %0"
            : "=r"(slot.result)
            : "r"(slot.result << 16), "0"(slot.result & 0xffff0000U));
    return slot.prefix == 7 ? slot.result : 1;
}
