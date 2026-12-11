#include "clear.c"
unsigned long emit_extra(void)
{
    unsigned long address;
    __asm__ __volatile__("leaq clear_inline(%%rip), %0" : "=r"(address));
    return address;
}
