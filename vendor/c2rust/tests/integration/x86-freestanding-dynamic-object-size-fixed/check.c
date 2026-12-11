#include <stddef.h>
extern size_t fixed_subobject(void), fixed_whole_object(void), fixed_one_past_end(void), fixed_string(void);
int main(void)
{
    return fixed_subobject() != 13 || fixed_whole_object() != 37 ||
           fixed_one_past_end() != 0 || fixed_string() != 4;
}
