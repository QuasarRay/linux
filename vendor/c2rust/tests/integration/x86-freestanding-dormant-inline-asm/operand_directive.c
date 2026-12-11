#include "clear.c"
void emit_extra(void)
{
    unsigned long count = 1;
    __asm__ __volatile__("addq $1, %0; .pushsection .data; .quad clear_inline; .popsection" : "+r"(count));
}
