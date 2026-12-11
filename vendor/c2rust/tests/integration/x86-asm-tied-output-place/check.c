extern unsigned tied_reads_before_output(unsigned);

int main(void)
{
    return tied_reads_before_output(0x12345678U) != 0x68ac0000U ||
           tied_reads_before_output(0x0000ffffU) != 0xffff0000U ||
           tied_reads_before_output(0x80008000U) != 0;
}
