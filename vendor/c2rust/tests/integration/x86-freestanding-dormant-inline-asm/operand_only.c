#include "clear.c"

unsigned long related_arithmetic(unsigned long *dst, unsigned long bit)
{
    unsigned long count = 1;
    _Bool found;
    __asm__ __volatile__("lock btsq %1,%0" : : "m"(*dst), "Ir"(bit) : "memory");
    __asm__ __volatile__("btq %2,%1" : "=@ccc"(found) : "m"(*dst), "Ir"(bit) : "memory");
    __asm__("addq $1, %0; adcq $0, %0" : "+r"(count));
    __asm__ __volatile__("" : : : "memory");
    return count + found;
}
