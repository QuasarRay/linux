#define main original_checks
#include "check.c"
#undef main

extern unsigned long related_arithmetic(unsigned long *, unsigned long);

int main(void)
{
    unsigned long words[2] = {0, 0};
    return original_checks() || related_arithmetic(words, 68) != 3 ||
           words[1] != 16 || words[0] != 0;
}
