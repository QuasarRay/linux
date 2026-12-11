register unsigned long stack_pointer asm("rsp");
void not_a_call(void) { asm volatile ("addq $8, %0" : "+r" (stack_pointer)); }
