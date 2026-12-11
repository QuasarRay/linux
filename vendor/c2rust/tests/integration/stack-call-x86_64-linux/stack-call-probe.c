register unsigned long stack_pointer asm("rsp");
volatile unsigned hits;
__attribute__((noinline)) void thunk(void) { ++hits; }
__attribute__((noinline)) unsigned call_thunk(void) {
    asm volatile("call thunk" : "+r" (stack_pointer) : : "memory", "rax");
    return hits;
}
int main(void) { return call_thunk() != 1 || call_thunk() != 2; }
