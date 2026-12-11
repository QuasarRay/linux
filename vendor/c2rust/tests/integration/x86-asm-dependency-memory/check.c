extern unsigned long asm_dependency_read(const unsigned long *, unsigned *);

int main(void)
{
    unsigned calls = 0;
    unsigned long value = 0x123456789abcdef0UL;
    if (asm_dependency_read(&value, &calls) != 0x123456789abcdef0UL || calls != 1)
        return 1;
    value = 17;
    return asm_dependency_read(&value, &calls) != 17 || calls != 2;
}
