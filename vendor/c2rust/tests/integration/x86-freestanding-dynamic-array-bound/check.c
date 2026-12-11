#include <stddef.h>
extern size_t remaining(size_t offset);
int main(void)
{
    for (size_t i = 0; i < 70; ++i)
        if (remaining(i) != (i < 64 ? 64 - i : 0)) return 1;
    return 0;
}
