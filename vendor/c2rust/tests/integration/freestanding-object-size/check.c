#include <stddef.h>

static int called;
void *advance(void) {
    ++called;
    return &called;
}

extern size_t unknown_object_size(unsigned mode);
int main(void) {
    return unknown_object_size(0) != (size_t)-1 ||
           unknown_object_size(1) != (size_t)-1 ||
           unknown_object_size(2) != 0 ||
           unknown_object_size(3) != 0 ||
           called != 0;
}
