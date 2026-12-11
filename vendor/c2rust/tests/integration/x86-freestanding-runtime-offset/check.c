typedef __SIZE_TYPE__ usize;
extern usize nested_offset(unsigned, unsigned, unsigned *);
extern usize ignored_offset(unsigned *);

int main(void)
{
    unsigned calls;
    if (nested_offset(0, 0, &calls) != 3 || calls != 0x101)
        return 1;
    if (nested_offset(2, 4, &calls) != 35 || calls != 0x305)
        return 2;
    calls = 1;
    if (ignored_offset(&calls) != 2 || calls != 2)
        return 3;
    return 0;
}
