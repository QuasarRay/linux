/* C READ_ONCE idiom: permit neither folding nor removal of the loads. */
int read_twice(int *p) {
    int a = *(const volatile int *)p;
    int b = *(const volatile int *)p;
    return a - b;
}
void read_discarded(int *p) {
    (void)*(const volatile int *)p;
}
void *read_pointer(void **slot) {
    return *(void *const volatile *)slot;
}
