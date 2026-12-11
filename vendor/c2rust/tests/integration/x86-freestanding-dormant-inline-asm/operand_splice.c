#include "clear.c"
unsigned long symbol_fragment __asm__("clear_");
unsigned long emit_extra(void)
{
    unsigned long address;
    __asm__ __volatile__("leaq %c1inline(%%rip), %0" : "=r"(address) : "i"(&symbol_fragment));
    return address;
}
