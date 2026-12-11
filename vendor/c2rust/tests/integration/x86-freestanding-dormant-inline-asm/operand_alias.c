#include "clear.c"
extern unsigned long apparent_data __asm__("clear_inline");
unsigned long emit_extra(void)
{
    unsigned long address;
    __asm__ __volatile__("leaq %c1(%%rip), %0" : "=r"(address) : "i"(&apparent_data));
    return address;
}
