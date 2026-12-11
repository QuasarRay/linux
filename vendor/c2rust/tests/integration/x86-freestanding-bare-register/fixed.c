void marker(unsigned long value)
{
    __asm__ __volatile__(".pushsection .c2rust_marker,\"a\"\n"
                         ".asciz \"%V0\"\n"
                         ".popsection" : : "a"(value));
}
