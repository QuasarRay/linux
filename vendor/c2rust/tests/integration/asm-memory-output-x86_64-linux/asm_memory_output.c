__attribute__((noinline)) void increment(unsigned long *counter) {
    asm("incq %0" : "+m" (*counter));
}
int main(void) {
    unsigned long counter = 41;
    increment(&counter);
    return counter != 42;
}
