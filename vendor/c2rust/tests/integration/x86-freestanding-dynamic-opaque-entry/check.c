#include <stddef.h>

size_t opaque_entry(const char *);
size_t checked_local(void);

int main(void)
{
    char bytes[8] = {0};
    return opaque_entry(bytes) != (size_t)-1 || checked_local() != 5;
}
