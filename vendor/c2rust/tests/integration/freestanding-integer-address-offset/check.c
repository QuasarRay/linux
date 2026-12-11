extern unsigned long saved_address(void);
extern unsigned long subtracted_address(void);
int main(void)
{
    return saved_address() != 0xdead000000000122UL || subtracted_address() != 0x120UL;
}
