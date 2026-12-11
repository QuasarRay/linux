#include <stdint.h>
char *end_of_buffer(char *, unsigned long);
char *previous_address(char *);
char *subtract_offset(char *, long);

int main(void)
{
    char *near_top = (char *)(UINTPTR_MAX - 20);
    if ((uintptr_t)end_of_buffer(near_top, 72) != UINTPTR_MAX)
        return 1;
    if ((uintptr_t)end_of_buffer(near_top, 5) != UINTPTR_MAX - 15)
        return 2;
    if ((uintptr_t)previous_address((void *)0) != UINTPTR_MAX)
        return 3;
    if ((uintptr_t)subtract_offset((void *)0, 1) != UINTPTR_MAX)
        return 4;
    return 0;
}
