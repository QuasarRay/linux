#include <stddef.h>
extern size_t member_limit(size_t requested), second_limit(size_t requested);
int main(void)
{
    return member_limit(128) != 13 || member_limit(5) != 5 ||
           second_limit(128) != 17 || second_limit(5) != 5;
}
